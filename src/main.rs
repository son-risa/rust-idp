// ピュア Rust 方針の明文化: unsafe を全面禁止する（lib.rs と同じ）。
#![forbid(unsafe_code)]

use rust_idp::{Client, JwkPub, MobileApp, Provider};

#[tokio::main]
async fn main() {
    // ログ: Cloud Run では構造化 JSON（Cloud Logging がフィールド解析→log-based metric/alert）。
    // ローカルは人間可読のまま。管理者サブコマンドの分岐より前に初期化する:
    // 以前はサーバ起動パスの直前で初期化していたため、サブコマンド(mint/disable-account等)
    // 内の tracing::error!/warn! がサブスクライバ未設置のまま呼ばれ、実行時に完全に
    // 握りつぶされていた(server起動パスの request handler には影響しない——そちらは
    // 元々この初期化より後にしか到達しないため)。
    let env_filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    if std::env::var("K_SERVICE").is_ok() {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(env_filter)
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(env_filter).init();
    }

    // 管理者用サブコマンド（out-of-band）。サーバ起動前に分岐する。
    let argv: Vec<String> = std::env::args().collect();
    #[cfg(feature = "gcp")]
    if rust_idp::gcp::run_admin_command(&argv).await {
        return;
    }
    #[cfg(not(feature = "gcp"))]
    if let Some(cmd) = argv
        .get(1)
        .filter(|c| rust_idp::AdminCommand::from_name(c).is_some())
    {
        eprintln!(
            "{cmd}: Firestore を使うので、gcp の feature を付けて build した binary でだけ使えます"
        );
        std::process::exit(2);
    }

    // ORIGIN = スキーム+ホスト（例 https://id.amate.ai）。
    // BASE_PATH = Hosting rewrite のパス接頭辞（例 /roidc）。issuer = ORIGIN + BASE_PATH。
    let origin = std::env::var("ORIGIN").unwrap_or_else(|_| "http://localhost:8080".into());
    let base_path = std::env::var("BASE_PATH").unwrap_or_default();
    let issuer = format!("{origin}{base_path}");

    // demo-rp / ciba-rp は Step5 の移行(migrate-static-clients)で
    // Firestore(clients/)へ移り、resolve_client の静的Map→Firestoreフォールバック経由で
    // 解決される（static_app_clients は移行コマンド専用の定義源として gcp.rs に在る）。
    // このため Firestore が未配線のローカル実行(FIRESTORE_EMULATOR_HOST 未設定)では
    // これらのクライアントは解決できない点に注意（demo-rp 等の動作確認には
    // FIRESTORE_EMULATOR_HOST を設定し migrate-static-clients を流し込んでおくこと）。
    let mut provider = Provider::new(issuer.clone())
        .with_base_path(base_path.clone())
        .with_invite_clients(client_ids_from_env("INVITE_CLIENT_IDS"))
        .with_introspection_clients(client_ids_from_env("INTROSPECTION_CLIENT_IDS"));

    if let Some(app) = mobile_app_from_env() {
        provider = provider.with_mobile_app(app);
    }
    provider = provider.with_passkey_apple_app_ids(apple_app_ids_from_env("PASSKEY_APPLE_APP_IDS"));

    // FAPI2 conformance 用の静的クライアント（fapi-1 = client / fapi-2 = client2）。
    // FAPI 認定スイートは動的登録 variant を持たず静的クライアント専用なので、認定時のみ
    // env で公開鍵（FAPI{1,2}_X/Y/KID）を与えて登録する。env 未設定の本番では登録されない
    // （= パラメータ切替: 鍵 env を入れれば ON、外せば OFF）。private_key_jwt + PAR + PKCE + DPoP。
    for (id, prefix) in [("fapi-1", "FAPI1"), ("fapi-2", "FAPI2")] {
        if let Some(client) = fapi_client_from_env(id, prefix) {
            tracing::info!("registered FAPI conformance client {id} from env");
            provider = provider.with_client(client);
        }
    }

    #[cfg(feature = "gcp")]
    let configured = rust_idp::gcp::configure_from_env(provider).await;
    // gcp 無しの binary を Cloud Run に載せると、起動ごとの鍵とメモリ上の保存先で本番を名乗ってしまう。
    // gcp 付きの binary が正規の鍵を読めないときと同じく、起動しない。
    #[cfg(not(feature = "gcp"))]
    let configured = if std::env::var("K_SERVICE").is_ok() {
        Err("built without the gcp feature; refusing to start on Cloud Run".to_string())
    } else {
        Ok(provider)
    };
    let provider = match configured {
        Ok(provider) => provider,
        Err(e) => {
            tracing::error!("FATAL: {e}");
            std::process::exit(1);
        }
    };
    #[cfg(feature = "gcp")]
    if std::env::var_os("SQLITE_PATH").is_some() {
        tracing::warn!("SQLITE_PATH is ignored: built with the gcp feature (storage is Firestore)");
    }
    #[cfg(not(feature = "gcp"))]
    if std::env::var("FIRESTORE_EMULATOR_HOST").is_ok() {
        tracing::warn!("FIRESTORE_EMULATOR_HOST is ignored: built without the gcp feature");
    }
    #[cfg(not(feature = "gcp"))]
    let provider = match with_storage(
        provider,
        std::env::var_os("SQLITE_PATH")
            .as_deref()
            .map(std::path::Path::new),
    ) {
        Ok(provider) => provider,
        Err(e) => {
            tracing::error!("FATAL: {e}");
            std::process::exit(1);
        }
    };
    let app = rust_idp::router(provider);

    if std::env::var("K_SERVICE").is_ok() {
        // Cloud Run は $PORT を 0.0.0.0 で待ち受ける。
        let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
            .await
            .unwrap();
        tracing::info!("rust-idp listening on 0.0.0.0:{port} (issuer={issuer})");
        axum::serve(listener, app).await.unwrap();
    } else {
        // ローカルは IPv4/IPv6 ループバック両方で待つ。Conformance Tool(Chromium)が
        // localhost を ::1 に解決しても届くようにする（127.0.0.1 だけだと Failed to fetch）。
        let port = std::env::var("ADDR")
            .ok()
            .and_then(|a| a.rsplit(':').next().map(|s| s.to_string()))
            .or_else(|| std::env::var("PORT").ok())
            .unwrap_or_else(|| "8080".into());
        let v4 = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
            .await
            .unwrap();
        let app2 = app.clone();
        tracing::info!(
            "rust-idp local listening on 127.0.0.1:{port} and [::1]:{port} (issuer={issuer})"
        );
        match tokio::net::TcpListener::bind(format!("[::1]:{port}")).await {
            Ok(v6) => {
                let _ = tokio::join!(axum::serve(v4, app), axum::serve(v6, app2),);
            }
            Err(e) => {
                tracing::warn!("IPv6 loopback bind failed ({e}); IPv4 only");
                axum::serve(v4, app).await.unwrap();
            }
        }
    }
}

/// gcp 無しでは、SQLITE_PATH があれば利用者・passkey・セッションとトークン・CIBA をその SQLite の file に置く。
/// 無ければメモリに置く（process を止めると消える）。file を指したのに開けなければ、メモリで動かず Err。
#[cfg(not(feature = "gcp"))]
fn with_storage(
    provider: Provider,
    sqlite_path: Option<&std::path::Path>,
) -> Result<Provider, String> {
    match sqlite_path {
        Some(path) => with_sqlite(provider, path),
        None => Ok(in_memory(provider)),
    }
}

#[cfg(not(feature = "gcp"))]
fn in_memory(provider: Provider) -> Provider {
    let docs = std::sync::Arc::new(rust_idp::MemoryDocumentStore::default());
    provider
        .with_document_store(docs.clone())
        .with_store(std::sync::Arc::new(rust_idp::MemoryStore::with_documents(
            docs,
        )))
}

#[cfg(all(not(feature = "gcp"), feature = "sqlite"))]
fn with_sqlite(provider: Provider, path: &std::path::Path) -> Result<Provider, String> {
    let p = rust_idp::sqlite::configure(provider, path)
        .map_err(|e| format!("cannot open SQLITE_PATH {}: {e}", path.display()))?;
    tracing::info!("storage: SQLite file {}", path.display());
    Ok(p)
}

/// 保存先を指したのにメモリで動くと、止めたときに利用者が消える。起動しない。
#[cfg(all(not(feature = "gcp"), not(feature = "sqlite")))]
fn with_sqlite(_provider: Provider, _path: &std::path::Path) -> Result<Provider, String> {
    Err("SQLITE_PATH is set, but built without the sqlite feature".into())
}

/// カンマ区切りの client_id の一覧。未設定なら空。
fn client_ids_from_env(name: &str) -> Vec<String> {
    std::env::var(name)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect()
}

/// 登録の画面から開くアプリと AASA。4 つが揃っていれば Some。
fn mobile_app_from_env() -> Option<MobileApp> {
    Some(MobileApp {
        name: std::env::var("APP_NAME").ok()?,
        scheme: std::env::var("APP_SCHEME").ok()?,
        android_package: std::env::var("APP_ANDROID_PACKAGE").ok()?,
        apple_app_id: std::env::var("APPLE_APP_ID").ok()?,
    })
}

/// カンマ区切りの Apple の appID（`TEAMID.bundle.id`）。書き違いは AASA に黙って載り、
/// アプリの passkey が通らない原因が見えなくなるので、起動しない。
fn apple_app_ids_from_env(name: &str) -> Vec<String> {
    match checked_apple_app_ids(client_ids_from_env(name)) {
        Ok(ids) => ids,
        Err(id) => {
            tracing::error!("FATAL: {name} has a malformed app id (want TEAMID.bundle.id): {id}");
            std::process::exit(1);
        }
    }
}

/// 形の違う appID があれば、その 1 つ目を返す。
fn checked_apple_app_ids(ids: Vec<String>) -> Result<Vec<String>, String> {
    match ids.iter().find(|id| !is_apple_app_id(id)) {
        Some(bad) => Err(bad.clone()),
        None => Ok(ids),
    }
}

/// Team ID は英大文字と数字の 10 文字。その後に `.` と空でない bundle id。
fn is_apple_app_id(id: &str) -> bool {
    match id.split_once('.') {
        Some((team, bundle)) => {
            team.len() == 10
                && team
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                && !bundle.is_empty()
                && !bundle.starts_with('.')
                && !bundle.ends_with('.')
                && !bundle.contains("..")
                && bundle
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        }
        None => false,
    }
}

/// FAPI conformance クライアントを env から組む。`{prefix}_X` `{prefix}_Y` `{prefix}_KID`
/// が全て揃っていれば Some。揃っていなければ None（= 本番で未登録）。
/// redirect は認定スイートの alias コールバック固定（`CONFORMANCE_FAPI_CALLBACK` で上書き可）。
fn fapi_client_from_env(client_id: &str, prefix: &str) -> Option<Client> {
    let x = std::env::var(format!("{prefix}_X")).ok()?;
    let y = std::env::var(format!("{prefix}_Y")).ok()?;
    let kid = std::env::var(format!("{prefix}_KID")).ok()?;
    Some(fapi_client(
        client_id,
        JwkPub { kid, x, y },
        std::env::var("CONFORMANCE_FAPI_CALLBACK").ok(),
    ))
}

/// env を直接読まない純粋関数にしているのは、試験で set_var（並行試験間で競合する）を使わずに済ませるため。
/// 認定スイートは client2 で `<callback>?dummy1=lorem&dummy2=ipsum` を redirect_uri に使うので、
/// その形も登録する（redirect_uri は完全一致で照合する）。
fn fapi_client(client_id: &str, key: JwkPub, callback: Option<String>) -> Client {
    let callback = callback.unwrap_or_else(|| {
        "https://www.certification.openid.net/test/a/rustop-fapi2/callback".into()
    });
    let with_query = format!("{callback}?dummy1=lorem&dummy2=ipsum");
    Client {
        client_id: client_id.into(),
        redirect_uris: vec![callback, with_query],
        post_logout_redirect_uris: vec![],
        initiate_login_uri: None,
        token_endpoint_auth_method: "private_key_jwt".into(),
        client_secret: None,
        grant_types: vec!["authorization_code".into(), "refresh_token".into()],
        dpop_bound: true,
        jwks: vec![key],
        jwks_uri: None,
        require_par: true,
        require_pkce: true,
        id_token_signed_response_alg: None,
        scope: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{JwkPub, checked_apple_app_ids, fapi_client, is_apple_app_id};

    fn key() -> JwkPub {
        JwkPub {
            kid: "k".into(),
            x: "x".into(),
            y: "y".into(),
        }
    }

    #[test]
    fn the_fapi_client_also_accepts_the_callback_with_dummy_query() {
        let c = fapi_client("fapi-2", key(), None);
        assert_eq!(
            c.redirect_uris,
            vec![
                "https://www.certification.openid.net/test/a/rustop-fapi2/callback".to_string(),
                "https://www.certification.openid.net/test/a/rustop-fapi2/callback?dummy1=lorem&dummy2=ipsum".to_string(),
            ]
        );
    }

    #[test]
    fn an_overridden_fapi_callback_gets_the_same_two_forms() {
        let c = fapi_client("fapi-1", key(), Some("https://example.test/cb".into()));
        assert_eq!(
            c.redirect_uris,
            vec![
                "https://example.test/cb".to_string(),
                "https://example.test/cb?dummy1=lorem&dummy2=ipsum".to_string(),
            ]
        );
    }

    #[test]
    fn a_malformed_app_id_is_reported() {
        let ok = vec!["TEAM123456.com.example.a".to_string()];
        assert_eq!(checked_apple_app_ids(ok.clone()), Ok(ok));
        assert_eq!(
            checked_apple_app_ids(vec![
                "TEAM123456.com.example.a".into(),
                "com.example.b".into(),
            ]),
            Err("com.example.b".to_string())
        );
    }

    #[test]
    fn apple_app_ids_are_team_id_dot_bundle_id() {
        assert!(is_apple_app_id("TEAM123456.com.example.app"));
        assert!(is_apple_app_id("A1B2C3D4E5.ai.amate-app"));
        for bad in [
            "",
            "com.example.app",
            "team123456.com.example.app",
            "TEAM12345.com.example.app",
            "TEAM123456.",
            "TEAM123456..com",
            "TEAM123456.com.",
            "TEAM123456.com example",
            "TEAM123456",
        ] {
            assert!(!is_apple_app_id(bad), "{bad}");
        }
    }
}

/// 保存先の file を指したのに使えないときは、メモリで動かずに起動を止める（main が Err で exit する）。
#[cfg(all(test, not(feature = "gcp")))]
mod storage_tests {
    use super::{Provider, with_storage};

    fn provider() -> Provider {
        Provider::new("http://localhost:8099".to_string())
    }

    #[test]
    fn without_a_storage_file_the_server_runs_in_memory() {
        assert!(with_storage(provider(), None).is_ok());
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn an_unopenable_storage_file_stops_the_server() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing").join("idp.db");
        assert!(
            with_storage(provider(), Some(&path)).is_err(),
            "開けない file を指したのにメモリで動いた"
        );
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn a_storage_file_that_opens_is_used() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("idp.db");
        assert!(with_storage(provider(), Some(&path)).is_ok());
        assert!(path.exists());
    }

    #[cfg(not(feature = "sqlite"))]
    #[test]
    fn a_storage_file_without_the_sqlite_feature_stops_the_server() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("idp.db");
        assert!(
            with_storage(provider(), Some(&path)).is_err(),
            "sqlite 無しの binary で file を指したのにメモリで動いた"
        );
    }
}
