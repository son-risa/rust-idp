//! GCP（Cloud Run・Firestore・Cloud KMS・Secret Manager・FCM・Resend）に結びつく配線と、
//! 管理者用サブコマンド。本番の binary（main.rs）が使う。

use crate::audit_log::Outcome;
use crate::document_store::DocumentStore;
use crate::model::Client;
use crate::provider::Provider;
use crate::{
    account_admin, admin_store, audit_log, ciba, client_auth, dcr, dcr_store, dpop, firestore,
    firestore_store, jws, kms, mailer, registration,
};

/// KMS_ES256_VERIFY_ONLY・KMS_RS256_VERIFY_ONLY（カンマ区切りの cryptoKeyVersion の道。
/// 前後の空白と空の項は飛ばす）の版を 1 つずつ fetch（第 1 引数は RS256 か）で読み、
/// 署名には使わず jwks と ID Token の確かめにだけ載せる。読めなかった版は
/// kms_verify_only_key_skipped を記録して飛ばし、残りの版は載せる。
/// env と fetch を引数で受けるのは、本番の KMS を呼ばずに試すため。
pub(crate) async fn add_verify_only_keys<F, Fut>(
    mut provider: Provider,
    env: impl Fn(&str) -> Option<String>,
    fetch: F,
) -> Provider
where
    F: Fn(bool, String) -> Fut,
    Fut: std::future::Future<Output = Result<serde_json::Value, String>>,
{
    for (name, rs256) in [
        ("KMS_ES256_VERIFY_ONLY", false),
        ("KMS_RS256_VERIFY_ONLY", true),
    ] {
        let paths = env(name).unwrap_or_default();
        for path in paths.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            match fetch(rs256, path.to_string()).await {
                Ok(jwk) => {
                    tracing::info!(
                        "{name}: publishing kid {} for verification only",
                        jwk["kid"]
                    );
                    provider = provider.add_verify_only_jwk(jwk);
                }
                Err(e) => {
                    tracing::error!(event = "kms_verify_only_key_skipped", "{name} {path}: {e}");
                }
            }
        }
    }
    provider
}

/// 環境変数を見て、Provider に GCP の保存先・署名鍵・メール送信を差し込む。
///
/// Cloud Run 上 (K_SERVICE あり) では Firestore + KMS/Secret Manager + Resend を有効化。
/// ローカルで FIRESTORE_EMULATOR_HOST のみ設定されている場合は、Firestore 関連の配線
/// （Store/CibaStore/DPoP/private_key_jwt/registration 直叩き）だけをエミュレータへ向けて
/// 有効化する。KMS・Secret Manager は実 GCP 前提なので K_SERVICE 限定のまま
/// （ローカルは Provider::new の既定 ephemeral 鍵で動かす）。Resend は RESEND_API_KEY と
/// MAIL_FROM が両方あれば使い、無ければ LogMailer。
/// どちらも無ければ何も足さずに返す。本番で正規の署名鍵を読めなければ Err（呼ぶ側が起動を止める）。
pub async fn configure_from_env(mut provider: Provider) -> Result<Provider, String> {
    let use_firestore =
        std::env::var("K_SERVICE").is_ok() || std::env::var("FIRESTORE_EMULATOR_HOST").is_ok();
    if use_firestore {
        let fs = std::sync::Arc::new(firestore::Firestore::new(resolve_project()));
        if std::env::var("K_SERVICE").is_ok() {
            // 本番では正規の署名鍵を読めなければ起動を止める（起動ごとの一時鍵での縮退運用を禁止）。
            let (es256, rs256) = production_signers(&fs).await?;
            provider = provider.with_signer(es256).add_signer(rs256);
            // 鍵の入れ替えの前後に、署名には使わず jwks と ID Token の確かめにだけ載せる版
            // （カンマ区切りの cryptoKeyVersion の道）。読めなかった版は記録して飛ばし、起動は続ける:
            // 最小 0 台で起動のたびに KMS を読むので、止めると KMS の不調で全台が立たなくなる。
            // 飛ばした版の ID Token は、ログアウトの hint が確かめの画面に回るだけで、安全側に倒れる。
            provider = add_verify_only_keys(
                provider,
                |env| std::env::var(env).ok(),
                |rs256, path| {
                    let fs = fs.clone();
                    async move {
                        if rs256 {
                            kms::verify_only_rs256(&fs, &path).await
                        } else {
                            kms::verify_only_es256(&fs, &path).await
                        }
                    }
                },
            )
            .await;
        } // K_SERVICE 限定(KMS/Secret Manager 署名鍵)ここまで。

        // jti リプレイ防止を Firestore に分散化（インスタンス跨ぎで単回を保証）。
        // ここから下は use_firestore（K_SERVICE または FIRESTORE_EMULATOR_HOST）で共通。
        provider = provider.with_dpop(std::sync::Arc::new(dpop::Es256Dpop::with_store(fs.clone())));
        provider.client_auth.insert(
            "private_key_jwt".into(),
            std::sync::Arc::new(client_auth::PrivateKeyJwt::with_store(fs.clone())),
        );
        // セッション/コード/トークンも Firestore に永続化（インスタンス跨ぎ）。
        provider = provider
            .with_store(std::sync::Arc::new(firestore_store::FirestoreStore::new(
                fs.clone(),
            )))
            .with_ciba(std::sync::Arc::new(ciba::FirestoreCibaStore::new(
                fs.clone(),
            )))
            .with_firestore(fs);
        if let Ok(key) = std::env::var("RESEND_API_KEY") {
            // 差出人が無ければ Resend は使わず、メールはログに出す（リンクはそこから拾える）。
            match std::env::var("MAIL_FROM") {
                Ok(from) => {
                    provider = provider
                        .with_mailer(std::sync::Arc::new(mailer::ResendMailer::new(key, from)))
                }
                Err(_) => tracing::warn!(
                    "RESEND_API_KEY is set but MAIL_FROM is not; mail goes to the log instead of Resend"
                ),
            }
        }
    }
    Ok(provider)
}

type Signer = std::sync::Arc<dyn jws::JwsSigner>;

/// 本番の署名鍵 ES256・RS256（RS256 は OIDC Core §15.1 の必須）を読む。どちらかが読めなければ Err。
async fn production_signers(
    fs: &std::sync::Arc<firestore::Firestore>,
) -> Result<(Signer, Signer), String> {
    both_signing_keys(
        production_signing_key(
            "ES256",
            kms_signer(fs, "KMS_ES256_KEY", false),
            secret_manager_signer(fs.as_ref(), "oidc-signing-key-es256", false),
        ),
        production_signing_key(
            "RS256",
            kms_signer(fs, "KMS_RS256_KEY", true),
            secret_manager_signer(fs.as_ref(), "oidc-signing-key-rs256", true),
        ),
    )
    .await
}

/// ES256・RS256 の両方が読めたときだけ Ok。ES256 が読めなければ RS256 は読まない。
async fn both_signing_keys(
    es256: impl std::future::Future<Output = Result<Signer, String>>,
    rs256: impl std::future::Future<Output = Result<Signer, String>>,
) -> Result<(Signer, Signer), String> {
    let es256 = es256.await?;
    let rs256 = rs256.await?;
    Ok((es256, rs256))
}

/// Cloud KMS の鍵（秘密鍵をプロセスに展開しない）を先に使い、読めなければ Secret Manager の固定鍵を使う。
/// どちらも読めなければ Err を返し、その場で作った鍵には落ちない。Secret Manager は KMS が読めれば読まない。
async fn production_signing_key(
    alg: &str,
    kms: impl std::future::Future<Output = Option<Signer>>,
    secret_manager: impl std::future::Future<Output = Option<Signer>>,
) -> Result<Signer, String> {
    if let Some(s) = kms.await {
        return Ok(s);
    }
    secret_manager.await.ok_or_else(|| {
        format!(
            "no production {alg} signing key available; refusing to start with an ephemeral key"
        )
    })
}

async fn kms_signer(
    fs: &std::sync::Arc<firestore::Firestore>,
    env: &str,
    rs256: bool,
) -> Option<Signer> {
    let key = std::env::var(env).ok()?;
    let (alg, signer) = if rs256 {
        ("RS256", kms::KmsSigner::rs256(fs.clone(), &key).await)
    } else {
        ("ES256", kms::KmsSigner::es256(fs.clone(), &key).await)
    };
    match signer {
        Ok(s) => {
            tracing::info!("{alg} signing via Cloud KMS");
            Some(std::sync::Arc::new(s))
        }
        Err(e) => {
            tracing::error!("KMS {alg} init failed ({e}); falling back to Secret Manager");
            None
        }
    }
}

async fn secret_manager_signer(
    secrets: &impl SecretSource,
    name: &str,
    rs256: bool,
) -> Option<Signer> {
    let alg = if rs256 { "RS256" } else { "ES256" };
    let value = match secrets.access_secret(name).await {
        Ok(Some(v)) => v,
        Ok(None) => {
            tracing::error!("{alg} signing key not found in KMS or Secret Manager");
            return None;
        }
        Err(e) => {
            tracing::error!("{alg} secret access failed: {e}");
            return None;
        }
    };
    let signer: Result<Signer, String> = if rs256 {
        jws::Rs256Signer::from_pkcs8_pem(&value).map(|s| std::sync::Arc::new(s) as Signer)
    } else {
        jws::Es256Signer::from_scalar_b64(&value).map(|s| std::sync::Arc::new(s) as Signer)
    };
    match signer {
        Ok(s) => {
            tracing::info!("loaded {alg} signing key from Secret Manager");
            Some(s)
        }
        Err(e) => {
            tracing::error!("{alg} key from Secret Manager invalid: {e}");
            None
        }
    }
}

/// argv[1] が管理者用サブコマンドなら、それを実行して true を返す。サーバ起動前に呼ぶ。
pub async fn run_admin_command(argv: &[String]) -> bool {
    use crate::AdminCommand as C;
    let Some(cmd) = argv.get(1).and_then(|c| C::from_name(c)) else {
        return false;
    };
    let args = &argv[2..];
    match cmd {
        C::Mint => mint_iat(args).await,
        C::RevokeClient => revoke_client(args).await,
        C::GrantAdmin => grant_admin_cmd(args).await,
        C::RevokeAdmin => revoke_admin_cmd(args).await,
        C::DisableAccount => disable_account_cmd(args).await,
        C::EnableAccount => enable_account_cmd(args).await,
        C::MigrateStaticClients => migrate_static_clients_cmd(args).await,
        C::MigrateCredentials => migrate_credentials_cmd(args).await,
        C::SetClientScope => set_client_scope_cmd(args).await,
    }
    true
}

/// 管理者用 Initial Access Token 発行（制御つき DCR）。
///
/// `rust-idp mint --redirect-host <host> [--redirect-host ...] [--grant <gt> ...]
///     [--profile public|confidential-secret|confidential-key] [--ttl-hours N]`
///
/// --profile は発行するクライアントの認証方式を固定する（省略時 confidential-key = 従来唯一の
/// 挙動、private_key_jwt/FAPI2相当）。RP 側がリクエストで選ぶものではない——弱いプロファイルへの
/// 自己ダウングレードを防ぐため、管理者が mint 時に決める（[`dcr::ClientProfile`] 参照）。
///
/// Firestore へは Cloud Run のメタデータ SA で書くため **GCP 内（Cloud Run job 等）での実行を前提**
/// にする。生 IAT は stdout に一度だけ出すが、**この出力は実行ジョブのログ(Cloud Logging)に残る**。
/// 安全性は「Log Viewer 権限 + 短い TTL + 単回利用」に依存する（生は DB にはハッシュしか残さない）。
async fn mint_iat(args: &[String]) {
    let mut hosts: Vec<String> = vec![];
    let mut grants: Vec<String> = vec![];
    let mut ttl_hours: u64 = 24;
    let mut reusable = false;
    let mut profile = dcr::ClientProfile::ConfidentialKey;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--redirect-host" => match it.next() {
                Some(v) => hosts.push(v.clone()),
                None => fail("--redirect-host needs a value"),
            },
            "--grant" => match it.next() {
                Some(v) => grants.push(v.clone()),
                None => fail("--grant needs a value"),
            },
            "--profile" => match it.next().map(String::as_str) {
                Some("public") => profile = dcr::ClientProfile::Public,
                Some("confidential-secret") => profile = dcr::ClientProfile::ConfidentialSecret,
                Some("confidential-key") => profile = dcr::ClientProfile::ConfidentialKey,
                _ => fail("--profile needs one of: public, confidential-secret, confidential-key"),
            },
            "--ttl-hours" => match it.next().and_then(|v| v.parse().ok()) {
                Some(n) => ttl_hours = n,
                None => fail("--ttl-hours needs a positive integer"),
            },
            // conformance 専用: 期限内は単回消費しない（スイートがモジュール毎に多数登録するため）。
            // 短い TTL（例 2h）と組み合わせて使うこと。
            "--reusable" => reusable = true,
            other => fail(&format!("unknown arg {other}")),
        }
    }
    if hosts.is_empty() {
        fail("--redirect-host <host> を最低 1 つ指定してください");
    }
    if grants.is_empty() {
        grants = vec!["authorization_code".into(), "refresh_token".into()];
    }

    let fs = firestore::Firestore::new(resolve_project());
    let constraints = dcr::IatConstraints {
        allowed_redirect_hosts: hosts.clone(),
        allowed_grant_types: grants.clone(),
        profile,
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let expires_at = now + ttl_hours * 3600;
    let detail = format!(
        "profile={profile:?} hosts={} grants={} ttl_hours={ttl_hours} reusable={reusable}",
        hosts.join(","),
        grants.join(",")
    );
    let (raw, hash) = cli_result(
        "mint",
        mint_iat_on(&fs, &constraints, expires_at, reusable, &detail).await,
    );
    println!("initial_access_token:   {raw}");
    println!("token_hash:             {hash}");
    println!("profile:                {profile:?}");
    println!("allowed_redirect_hosts: {}", hosts.join(", "));
    println!("allowed_grant_types:    {}", grants.join(", "));
    println!("expires_at:             {expires_at} (epoch, +{ttl_hours}h)");
    println!("reusable:               {reusable}");
    eprintln!("注意: 生トークンの表示は一度だけ。この出力は Cloud Logging に残ります。");
}

/// demo-rp/ciba-rp の定義。Step5 完了により main() はこれを直接使わなく
/// なり（resolve_client の Firestore フォールバックで解決する）、migrate_static_clients_cmd
/// 専用の定義源として残る（再移行・検証時にここを見れば「あるべき姿」がわかる）。
/// ciba_rp_secret_hash は既にハッシュ済み（dcr::hash_token通過後）の
/// 値を渡すこと（ここでは平文を一切扱わない）。
fn static_app_clients(issuer: &str, ciba_rp_secret_hash: String) -> Vec<Client> {
    vec![
        // demo-rp: public client + PKCE。redirect_uri は内蔵コールバックページ。
        Client {
            client_id: "demo-rp".into(),
            redirect_uris: vec![format!("{issuer}/callback")],
            post_logout_redirect_uris: vec![format!("{issuer}/")],
            initiate_login_uri: None,
            token_endpoint_auth_method: "none".to_string(),
            client_secret: None,
            grant_types: vec!["authorization_code".into(), "refresh_token".into()],
            dpop_bound: true,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: false,
            id_token_signed_response_alg: None,
            scope: Some("ciba:approve".into()),
        },
        // CIBA Consumption Device 用クライアント（poll, client_secret_basic）。
        Client {
            client_id: "ciba-rp".into(),
            redirect_uris: vec![],
            post_logout_redirect_uris: vec![],
            initiate_login_uri: None,
            token_endpoint_auth_method: "client_secret_basic".into(),
            client_secret: Some(ciba_rp_secret_hash),
            grant_types: vec!["urn:openid:params:grant-type:ciba".into()],
            dpop_bound: false,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: false,
            id_token_signed_response_alg: None,
            scope: None,
        },
    ]
}

/// 監査の記録を変更の前に書く。書けなければ Err（呼び手は何も変えずに非 0 で終わる）。
async fn cli_begin(
    fs: &dyn DocumentStore,
    action: &str,
    target: &str,
    detail: &str,
) -> Result<audit_log::Started, String> {
    audit_log::begin(fs, "cli", action, target, detail)
        .await
        .map_err(|e| format!("監査ログを書けないので、何も変えずに止めます: {e}"))
}

/// Err なら `{cmd}: {e}` を出して 1 で終わる。
fn cli_result<T>(cmd: &str, r: Result<T, String>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{cmd}: {e}");
            std::process::exit(1);
        }
    }
}

/// IAT を作って保存する。戻り値は (生の IAT, ハッシュ)。
async fn mint_iat_on(
    fs: &dyn DocumentStore,
    constraints: &dcr::IatConstraints,
    expires_at: u64,
    reusable: bool,
    detail: &str,
) -> Result<(String, String), String> {
    let (raw, hash) = dcr::gen_random_token();
    let rec = cli_begin(fs, "mint_iat", &hash, detail).await?;
    if let Err(e) = dcr_store::put_iat(fs, &hash, constraints, expires_at, reusable).await {
        audit_log::finish(fs, rec, Outcome::Failed, &e).await;
        return Err(format!("IAT 保存に失敗: {e}"));
    }
    audit_log::finish(fs, rec, Outcome::Done, "").await;
    Ok((raw, hash))
}

fn fail(msg: &str) -> ! {
    eprintln!("mint: {msg}");
    std::process::exit(2);
}

/// 管理者用サブコマンド/Firestore配線が使う GCP プロジェクトIDの解決。
/// GCLOUD_PROJECT → GOOGLE_CLOUD_PROJECT の順。どちらも無ければ止まる（別のプロジェクトへ書かないため）。
pub(crate) fn resolve_project() -> String {
    match std::env::var("GCLOUD_PROJECT").or_else(|_| std::env::var("GOOGLE_CLOUD_PROJECT")) {
        Ok(project) => project,
        Err(_) => {
            tracing::error!(
                "FATAL: set GCLOUD_PROJECT or GOOGLE_CLOUD_PROJECT to the GCP project id"
            );
            std::process::exit(2);
        }
    }
}

/// 管理者用クライアント revoke（制御つき DCR）。
///
/// `rust-idp revoke-client <client_id>`
///
/// clients/{client_id} を削除する。失効の意味論は [`dcr_store::revoke_client`] 参照
/// （新規認可・refresh は即停止、発行済み AT は ≤15 分で自然失効）。mint 同様 GCP 内実行前提。
async fn revoke_client(args: &[String]) {
    let client_id = match args.first() {
        Some(id) if !id.starts_with('-') => id.clone(),
        _ => {
            eprintln!("revoke-client: usage: rust-idp revoke-client <client_id>");
            std::process::exit(2);
        }
    };
    let fs = firestore::Firestore::new(resolve_project());
    let out = cli_result("revoke-client", revoke_client_on(&fs, &client_id).await);
    println!("{out}");
}

async fn revoke_client_on(fs: &dyn DocumentStore, client_id: &str) -> Result<String, String> {
    let rec = cli_begin(fs, "revoke_client", client_id, "").await?;
    let r = dcr_store::revoke_client(fs, client_id).await;
    audit_log::finish_removal(fs, rec, &r).await;
    match r {
        Ok(true) => Ok(format!(
            "revoked: {client_id}（新規認可・refresh は即停止、発行済み AT は ≤15 分で失効）"
        )),
        Ok(false) => Err(format!("not found: {client_id}")),
        Err(e) => Err(format!("失敗: {e}")),
    }
}

/// --email の値を、accounts コレクションのキー（web/register.rs が signup 時に
/// 適用する trim + to_lowercase）と同じ正規化をかけて返す。ここで揃えないと、大文字/
/// 前後空白混じりのメール指定が accounts/{email} に一致せず「account not found」になる。
fn parse_email_arg(cmd: &str, args: &[String]) -> String {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--email"
            && let Some(v) = it.next()
        {
            return v.trim().to_lowercase();
        }
    }
    eprintln!("{cmd}: usage: rust-idp {cmd} --email <email>");
    std::process::exit(2);
}

/// 既にある client の登録の scope を置き換える。`--scope ""` で外す。
///
/// `rust-idp set-client-scope --client <client_id> --scope ciba:approve`
async fn set_client_scope_cmd(args: &[String]) {
    let usage = || -> ! {
        eprintln!(
            "set-client-scope: usage: rust-idp set-client-scope --client <client_id> --scope <scope>"
        );
        std::process::exit(2);
    };
    let (mut client_id, mut scope) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--client" => client_id = it.next().cloned(),
            "--scope" => {
                scope = it
                    .next()
                    .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
            }
            // 引用符を付けずに `--scope openid ciba:approve` と書くと、後ろの語が黙って捨てられる。
            _ => usage(),
        }
    }
    let (Some(client_id), Some(scope)) = (client_id, scope) else {
        usage()
    };
    let scope = (!scope.is_empty()).then_some(scope);
    let fs = firestore::Firestore::new(resolve_project());
    let out = cli_result(
        "set-client-scope",
        set_client_scope_on(&fs, &client_id, scope).await,
    );
    println!("{out}");
}

async fn set_client_scope_on(
    fs: &dyn DocumentStore,
    client_id: &str,
    scope: Option<String>,
) -> Result<String, String> {
    let detail = format!("scope={}", scope.as_deref().unwrap_or(""));
    let rec = cli_begin(fs, "set_client_scope", client_id, &detail).await?;
    let r = dcr_store::set_client_scope(fs, client_id, scope).await;
    let (result, outcome) = match &r {
        Ok(dcr_store::SetScopeResult::Updated) => (Outcome::Done, String::new()),
        Ok(dcr_store::SetScopeResult::Unchanged) => (Outcome::Unchanged, String::new()),
        Ok(dcr_store::SetScopeResult::NotFound) => (Outcome::Unchanged, "not_found".into()),
        Ok(dcr_store::SetScopeResult::Conflict) => (Outcome::Refused, "conflict".to_string()),
        Err(e) => (Outcome::Failed, e.clone()),
    };
    audit_log::finish(fs, rec, result, &outcome).await;
    match r {
        Ok(dcr_store::SetScopeResult::Updated) => Ok(format!("updated: {client_id} {detail}")),
        Ok(dcr_store::SetScopeResult::Unchanged) => Ok(format!("unchanged: {client_id}")),
        Ok(dcr_store::SetScopeResult::NotFound) => {
            Err(format!("Firestore に {client_id} がありません"))
        }
        Ok(dcr_store::SetScopeResult::Conflict) => Err(format!(
            "他の書き込みと競合しました。もう一度実行してください: {client_id}"
        )),
        Err(e) => Err(format!("失敗: {e}")),
    }
}

/// 管理者権限の付与（初回シード含む）。
///
/// `rust-idp grant-admin --email <email>`
///
/// accounts/{email} から account_id を引いて admins/{account_id} に書く（[`admin_store::grant_admin`]）。
/// 対象は先に passkey 登録済みであること。mint/revoke-client 同様 GCP 内実行前提。
async fn grant_admin_cmd(args: &[String]) {
    let email = parse_email_arg("grant-admin", args);
    let fs = firestore::Firestore::new(resolve_project());
    let out = cli_result("grant-admin", grant_admin_on(&fs, &email).await);
    println!("{out}");
}

async fn grant_admin_on(fs: &dyn DocumentStore, email: &str) -> Result<String, String> {
    let account_id = resolve_account_id(fs, email).await?;
    let rec = cli_begin(fs, "grant_admin", &account_id, &format!("email={email}")).await?;
    let r = admin_store::grant_admin(fs, &account_id, "cli").await;
    let (result, outcome) = match &r {
        Ok(admin_store::GrantAdminResult::Granted) => (Outcome::Done, String::new()),
        Ok(admin_store::GrantAdminResult::AlreadyAdmin) => {
            (Outcome::Unchanged, "already_admin".into())
        }
        Ok(admin_store::GrantAdminResult::Conflict) => (Outcome::Refused, "conflict".to_string()),
        Err(e) => (Outcome::Failed, e.clone()),
    };
    audit_log::finish(fs, rec, result, &outcome).await;
    match r {
        Ok(admin_store::GrantAdminResult::Granted) => {
            Ok(format!("granted: {email} (account_id={account_id})"))
        }
        Ok(admin_store::GrantAdminResult::AlreadyAdmin) => {
            Ok(format!("already admin: {email} (account_id={account_id})"))
        }
        Ok(admin_store::GrantAdminResult::Conflict) => Err(format!(
            "他の書き込みと競合しました。もう一度実行してください: {email}"
        )),
        Err(e) => Err(format!("失敗: {e}")),
    }
}

/// email から account_id を引く（grant-admin/revoke-admin 共通）。
/// accountId フィールドが空/欠落の壊れたドキュメントを、空文字列の account_id のまま
/// admin_store へ渡さないようここで弾く（空文字列は他のどのセッションの account_id とも
/// 一致しないはずだが、不正な入力を admin_store 層まで運ばない防御として明示的に検査する）。
async fn resolve_account_id(fs: &dyn DocumentStore, email: &str) -> Result<String, String> {
    let account_id = match registration::get_account(fs, email).await {
        Ok(Some(a)) => a.account_id,
        Ok(None) => {
            return Err(format!(
                "account not found: {email}（先に passkey 登録を済ませてください）"
            ));
        }
        Err(e) => return Err(format!("account lookup failed: {e}")),
    };
    if account_id.trim().is_empty() {
        return Err(format!(
            "account record for {email} has no accountId (破損データの可能性)"
        ));
    }
    Ok(account_id)
}

/// 管理者権限の剥奪。最後の1人は拒否される（[`admin_store::revoke_admin`] 参照）。
///
/// `rust-idp revoke-admin --email <email>`
async fn revoke_admin_cmd(args: &[String]) {
    let email = parse_email_arg("revoke-admin", args);
    let fs = firestore::Firestore::new(resolve_project());
    let out = cli_result("revoke-admin", revoke_admin_on(&fs, &email).await);
    println!("{out}");
}

async fn revoke_admin_on(fs: &dyn DocumentStore, email: &str) -> Result<String, String> {
    let account_id = resolve_account_id(fs, email).await?;
    let rec = cli_begin(fs, "revoke_admin", &account_id, &format!("email={email}")).await?;
    let r = admin_store::revoke_admin(fs, &account_id).await;
    let (result, outcome) = match &r {
        Ok(admin_store::RevokeAdminResult::Revoked) => (Outcome::Done, String::new()),
        Ok(admin_store::RevokeAdminResult::NotAdmin) => (Outcome::Unchanged, "not_admin".into()),
        Ok(admin_store::RevokeAdminResult::LastAdminGuard) => {
            (Outcome::Refused, "last_admin".into())
        }
        Ok(admin_store::RevokeAdminResult::Conflict) => (Outcome::Refused, "conflict".to_string()),
        Err(e) => (Outcome::Failed, e.clone()),
    };
    audit_log::finish(fs, rec, result, &outcome).await;
    match r {
        Ok(admin_store::RevokeAdminResult::Revoked) => {
            Ok(format!("revoked: {email} (account_id={account_id})"))
        }
        Ok(admin_store::RevokeAdminResult::NotAdmin) => Err(format!("not an admin: {email}")),
        Ok(admin_store::RevokeAdminResult::LastAdminGuard) => {
            Err(format!("拒否: 最後の管理者は剥奪できません: {email}"))
        }
        Ok(admin_store::RevokeAdminResult::Conflict) => Err(format!(
            "他の書き込みと競合しました。もう一度実行してください: {email}"
        )),
        Err(e) => Err(format!("失敗: {e}")),
    }
}

/// アカウントの凍結。新規ログイン/CIBA承認を拒否し、既存の SSO セッションを破棄する
/// （access/refresh token は対象外。TTL が短くローテーションするため。
/// [`account_admin::disable_account`] 参照）。
///
/// `rust-idp disable-account --email <email>`
async fn disable_account_cmd(args: &[String]) {
    let email = parse_email_arg("disable-account", args);
    let fs = std::sync::Arc::new(firestore::Firestore::new(resolve_project()));
    let store = firestore_store::FirestoreStore::new(fs.clone());
    let report = |label: &str, counts: &account_admin::RevocationCounts| {
        println!(
            "{label}: {email} (sessions={} access_tokens={} refresh_tokens={})",
            counts.sessions, counts.access_tokens, counts.refresh_tokens
        );
    };
    match account_admin::disable_account(&*fs, &store, "cli", &email).await {
        Ok(account_admin::DisableOutcome::Disabled(counts)) => report("disabled", &counts),
        Ok(account_admin::DisableOutcome::AlreadyDisabled(counts)) => {
            report("already disabled", &counts)
        }
        Ok(account_admin::DisableOutcome::NotFound) => {
            eprintln!("disable-account: account not found: {email}");
            std::process::exit(1);
        }
        Err(account_admin::OpError::RevocationIncomplete(c)) => {
            let unknown = if c.query_errors.is_empty() {
                String::new()
            } else {
                format!("（ほかに、探せなかった種類がある: {:?}）", c.query_errors)
            };
            eprintln!(
                "disable-account: 凍結は済み。失効しきれなかった session・token が {} 件ある{unknown}。もう一度実行して失効し直す",
                c.delete_errors
            );
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("disable-account: 失敗: {e}");
            std::process::exit(1);
        }
    }
}

/// アカウント凍結の解除。
///
/// `rust-idp enable-account --email <email>`
async fn enable_account_cmd(args: &[String]) {
    let email = parse_email_arg("enable-account", args);
    let fs = firestore::Firestore::new(resolve_project());
    match account_admin::enable_account(&fs, "cli", &email).await {
        Ok(account_admin::EnableOutcome::Enabled) => println!("enabled: {email}"),
        Ok(account_admin::EnableOutcome::AlreadyEnabled) => println!("already enabled: {email}"),
        Ok(account_admin::EnableOutcome::NotFound) => {
            eprintln!("enable-account: account not found: {email}");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("enable-account: 失敗: {e}");
            std::process::exit(1);
        }
    }
}

/// 環境変数を必須として取得する。未設定/空でもフォールバックしない
/// （migrate_static_clients_cmd 専用。ORIGIN が未設定のまま実行すると、
/// main() 自体はローカル開発向けに `http://localhost:8080` へ静かにフォールバックするが、
/// 移行コマンドでこれをやると誤った redirect_uris を本番Firestoreへ永続化してしまう。
/// dcr_store::save_client は create_if_absent のため、後から静かに上書き修正することもできず
/// 手動削除が要る事故になる。フォールバックせず即座に失敗させ、正しい値を明示させる）。
fn require_env(name: &str) -> String {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!(
                "migrate-static-clients: 環境変数 {name} が必要です（未設定時のフォールバックは行いません）"
            );
            std::process::exit(2);
        }
    }
}

/// Secret Manager から取得したclient_secretをハッシュ化する。取得できた値がたまたま
/// 同名の環境変数にも設定されていれば一致を確認する: 本コマンドはSecret Managerを直接
/// 読む唯一の経路（Step5完了によりmain()はCIBA_RP_SECRETを一切読まなくなり、
/// これらのclient_secretはFirestoreに保存済みのハッシュのみを唯一の正とする）。それでも
/// 念のため、たまたま同名の環境変数が設定されていれば一致を確認する（食い違いに気づかず
/// 誤ったハッシュをFirestoreへ書き込むと、save_client が create_if_absent のため事後修正も
/// 手動削除が要る）。ローカル実行では通常env var未設定なので、その場合はSecret Manager
/// の値をそのまま信頼する。
async fn secret_hash_from_manager_verified(
    fs: &firestore::Firestore,
    name: &'static str,
) -> String {
    let raw = match fs.access_secret(name).await {
        Ok(Some(v)) => v,
        Ok(None) => {
            eprintln!("migrate-static-clients: Secret Manager に {name} が見つかりません");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("migrate-static-clients: {name} の取得に失敗: {e}");
            std::process::exit(1);
        }
    };
    if let Ok(env_val) = std::env::var(name)
        && env_val != raw
    {
        eprintln!(
            "migrate-static-clients: 環境変数 {name} と Secret Manager の値が一致しません。どちらが正か確認してください。"
        );
        std::process::exit(1);
    }
    dcr::hash_token(&raw)
}

/// demo-rp/ciba-rp を Firestore(clients/)へ一度きり移行する(Step5)。
/// main() は既にこれらの静的登録(.with_client)を持たず、resolve_client の Firestore
/// フォールバックのみで解決する。**そのため、このコマンドを対象のFirestoreデータベースへ
/// 実行し終える前に新しいバイナリをデプロイすると、そのデータベースを向いているサービスは
/// これら3クライアントを一切解決できなくなる**（本番/stagingでそれぞれ別のFirestore
/// データベースを使う構成では、両方に対して実行すること。デプロイ順序を守るための
/// 自動チェックはコード側にもCI/CD側にも無いため、運用上の手順として徹底する必要がある）。
///
/// client_secret は Secret Manager の CIBA_RP_SECRET の**現在値**をハッシュ化して保存する
/// （新規生成しない。既存の外部RP統合のsecretをローテーションさせないため）。
///
/// qm-rp は 2026-09-19 に廃止した。AmateQM(qm) は DCR で登録した client を使っており、
/// 静的登録の qm-rp はどこからも参照されていなかった（portal の OIDC_CLIENT_ID が実体）。
/// mobile-rp（承認アプリ fido2demo の登録）は 2026-12 に移行コマンドの定義から外した。Firestore の行は
/// `revoke-client mobile-rp` で消す。上の「3クライアント」は 2 つに読み替えること。
///
/// ドライランは Firestore の現状（各client_idが既にあるか）だけ確認する。Secret Manager
/// へは触れないため、Secret Manager の IAM 権限が無くても事前確認できる
/// （逆に --apply は常に Secret Manager アクセスが要る。FIRESTORE_EMULATOR_HOST を立てた
/// だけのローカル実行では --apply できない）。
///
/// `rust-idp migrate-static-clients`          # ドライラン
/// `rust-idp migrate-static-clients --apply`  # 実行
///
/// dcr_store::save_client は create_if_absent なので、既に移行済みのclient_idに対する
/// 再実行は上書きせずエラーになる（静かな上書きを防ぐ。再移行したい場合はFirestore側の
/// ドキュメントを先に削除すること）。書き込み後は即座に読み戻して意図通りの内容が
/// 保存されたか検証する。1件でも失敗・不一致があれば exit(1) する
/// （eprintln だけで exit 0 のままだと、これを起点に静的登録を削除する後続作業が
/// 「全件成功した」と誤認して本番の認証を壊しかねない）。
async fn migrate_static_clients_cmd(args: &[String]) {
    let apply = args.iter().any(|a| a == "--apply");
    let fs = firestore::Firestore::new(resolve_project());

    if !apply {
        println!("[dry-run] project={}", fs.project());
        for id in ["demo-rp", "ciba-rp"] {
            let status = if dcr_store::load_client(&fs, id).await.is_some() {
                "既にFirestoreに存在（--apply はこの client_id をエラーにします）"
            } else {
                "未移行（--apply で移行されます）"
            };
            println!("  {id}: {status}");
        }
        return;
    }

    let origin = require_env("ORIGIN");
    let base_path = std::env::var("BASE_PATH").unwrap_or_default();
    let issuer = format!("{origin}{base_path}");
    let ciba_rp_secret_hash = secret_hash_from_manager_verified(&fs, "CIBA_RP_SECRET").await;

    let mut had_error = false;
    for c in static_app_clients(&issuer, ciba_rp_secret_hash) {
        match migrate_static_client_on(&fs, &c).await {
            Ok(()) => println!("migrated (verified): {}", c.client_id),
            Err(e) => {
                eprintln!("migrate-static-clients: {}: {e}", c.client_id);
                had_error = true;
            }
        }
    }
    if had_error {
        eprintln!(
            "migrate-static-clients: 一部のクライアントで失敗しました。上記を確認してください。"
        );
        std::process::exit(1);
    }
}

/// 1 つの client を保存し、読み戻して確かめる。
async fn migrate_static_client_on(fs: &dyn DocumentStore, c: &Client) -> Result<(), String> {
    let rec = cli_begin(fs, "migrate_static_client", &c.client_id, "").await?;
    let expected_json = serde_json::to_string(c).unwrap();
    let r = match dcr_store::save_client(fs, c).await {
        Ok(()) => match dcr_store::load_client(fs, &c.client_id).await {
            Some(saved) if serde_json::to_string(&saved).unwrap() == expected_json => Ok(()),
            Some(_) => Err("書き込み後の読み戻しが一致しません".to_string()),
            None => Err("書き込み後に読み戻せません".to_string()),
        },
        Err(e) => Err(e),
    };
    match &r {
        Ok(()) => audit_log::finish(fs, rec, Outcome::Done, "").await,
        Err(e) => audit_log::finish(fs, rec, Outcome::Failed, e).await,
    }
    r
}

/// 1 つのアカウントの passkey を credentials/ へ写す。一覧を読んだ後に消えたアカウントは、記録せずに飛ばす。
/// accountId の確かめは migrate_locked が行う。
async fn migrate_credentials_on(fs: &dyn DocumentStore, email: &str) -> Result<(), String> {
    let Some(a) = registration::get_account(fs, email).await? else {
        return Ok(());
    };
    let account_id = a.account_id;
    let rec = cli_begin(
        fs,
        "migrate_credentials",
        &account_id,
        &format!("email={email}"),
    )
    .await?;
    match registration::migrate_account(fs, email).await {
        Ok(moved) => {
            let result = if moved {
                Outcome::Done
            } else {
                Outcome::Unchanged
            };
            audit_log::finish(fs, rec, result, "").await;
            Ok(())
        }
        Err(e) => {
            audit_log::finish(fs, rec, Outcome::Failed, &e).await;
            Err(e)
        }
    }
}

/// accounts/{email} のフィールドに 1 本だけ持っていた passkey を credentials/{credentialId} へ写す。
/// 何度流してもよい（移し終えたアカウントは飛ばす）。古いフィールドは消さない。
///
/// `rust-idp migrate-credentials`          # ドライラン（移すアカウントの数を出す）
/// `rust-idp migrate-credentials --apply`  # 実行
async fn migrate_credentials_cmd(args: &[String]) {
    let apply = args.iter().any(|a| a == "--apply");
    let fs = firestore::Firestore::new(resolve_project());
    let rows = match fs.list_collection("accounts").await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("migrate-credentials: accounts を読めません: {e}");
            std::process::exit(1);
        }
    };
    let pending: Vec<&String> = rows
        .iter()
        .filter(|(_, f, _)| !firestore::field_bool(f, "credentialsMigrated").unwrap_or(false))
        .map(|(email, _, _)| email)
        .collect();
    println!("accounts: {} / 未移行: {}", rows.len(), pending.len());
    if !apply {
        println!("ドライランです。移すには --apply を付けてください。");
        return;
    }
    let mut failed = 0;
    for email in pending {
        match migrate_credentials_on(&fs, email).await {
            Ok(_) => {}
            Err(e) => {
                failed += 1;
                eprintln!("migrate-credentials: {e}");
            }
        }
    }
    if failed > 0 {
        eprintln!("migrate-credentials: {failed} 件が失敗しました。もう一度流せます。");
        std::process::exit(1);
    }
    println!("done");
}

/// 署名鍵の秘密を読む口。本番は Secret Manager（Firestore の access_secret）。試験は読んだ値を差し替える。
trait SecretSource {
    async fn access_secret(&self, name: &str) -> Result<Option<String>, String>;
}

impl SecretSource for firestore::Firestore {
    async fn access_secret(&self, name: &str) -> Result<Option<String>, String> {
        firestore::Firestore::access_secret(self, name).await
    }
}

#[cfg(test)]
mod production_signing_key_tests {
    use super::*;

    fn some_key() -> Signer {
        std::sync::Arc::new(jws::Es256Signer::generate())
    }

    async fn not_read() -> Option<Signer> {
        panic!("Secret Manager must not be read when KMS has the key")
    }

    #[tokio::test]
    async fn without_kms_or_secret_manager_the_server_does_not_start() {
        let r = production_signing_key("ES256", async { None }, async { None }).await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn a_kms_key_is_used_without_reading_secret_manager() {
        let key = some_key();
        let kid = key.public_jwk()["kid"].clone();
        let got = production_signing_key("ES256", async { Some(key) }, not_read())
            .await
            .unwrap();
        assert_eq!(got.public_jwk()["kid"], kid);
    }

    #[tokio::test]
    async fn a_secret_manager_key_is_used_when_kms_has_none() {
        let key = some_key();
        let kid = key.public_jwk()["kid"].clone();
        let got = production_signing_key("ES256", async { None }, async { Some(key) })
            .await
            .unwrap();
        assert_eq!(got.public_jwk()["kid"], kid);
    }

    #[tokio::test]
    async fn an_unreadable_rs256_key_stops_the_server_even_when_es256_is_read() {
        let r = both_signing_keys(async { Ok(some_key()) }, async {
            Err("no production RS256 signing key available".to_string())
        })
        .await;
        assert!(r.is_err());
    }

    /// Secret Manager から読んだ値をそのまま返す。
    struct Secret(Result<Option<String>, String>);

    impl SecretSource for Secret {
        async fn access_secret(&self, _: &str) -> Result<Option<String>, String> {
            self.0.clone()
        }
    }

    /// KMS に鍵が無く、Secret Manager から `read` を読んだときの起動。
    async fn started_with(
        rs256: bool,
        read: Result<Option<String>, String>,
    ) -> Result<Signer, String> {
        let alg = if rs256 { "RS256" } else { "ES256" };
        let secret = Secret(read);
        production_signing_key(
            alg,
            async { None },
            secret_manager_signer(&secret, "k", rs256),
        )
        .await
    }

    /// RD-140: Secret Manager の値が無い・読めない・鍵として読み込めないときは、その場で作った鍵で動かずに起動を止める。
    #[tokio::test]
    async fn a_secret_manager_value_that_is_not_a_key_stops_the_server() {
        use p256::elliptic_curve::Generate;
        let scalar = jws::b64url(p256::ecdsa::SigningKey::generate().to_bytes());
        assert!(started_with(false, Ok(Some(scalar))).await.is_ok());
        for rs256 in [false, true] {
            for (name, read) in [
                ("鍵でない値", Ok(Some("not a key".to_string()))),
                ("無い", Ok(None)),
                ("読めない", Err("secret 500".to_string())),
            ] {
                assert!(
                    started_with(rs256, read).await.is_err(),
                    "{name} rs256={rs256}"
                );
            }
        }
    }
}

/// CLI の副命令のうち状態を変えるものは、監査の記録を 1 件ずつ残す。書けなければ何も変えずに Err（非 0 で終わる）。
#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::document_store::FailingDocs;
    use crate::store::MemoryStore;
    use serde_json::json;

    const EMAIL: &str = "u@example.com";
    const ACCOUNT: &str = "acc-u";

    #[derive(Clone, Copy, Debug)]
    enum Cmd {
        Mint,
        RevokeClient,
        SetClientScope,
        GrantAdmin,
        RevokeAdmin,
        DisableAccount,
        EnableAccount,
        MigrateStaticClients,
        MigrateCredentials,
    }

    const CMDS: [Cmd; 9] = [
        Cmd::Mint,
        Cmd::RevokeClient,
        Cmd::SetClientScope,
        Cmd::GrantAdmin,
        Cmd::RevokeAdmin,
        Cmd::DisableAccount,
        Cmd::EnableAccount,
        Cmd::MigrateStaticClients,
        Cmd::MigrateCredentials,
    ];

    fn client(id: &str) -> Client {
        static_app_clients("https://id.example.com", "h".to_string())
            .into_iter()
            .map(|mut c| {
                c.client_id = id.into();
                c
            })
            .next()
            .unwrap()
    }

    /// 利用者 1 人（passkey は古い形のフィールドに 1 本）と、管理者 1 人と、client 1 つ。
    /// 戻すは凍結済み、管理者を外すは管理者の利用者に対して打つ。
    async fn setup(fs: &dyn DocumentStore, cmd: Cmd) {
        let mut account = json!({
            "email": firestore::s(EMAIL),
            "accountId": firestore::s(ACCOUNT),
            "credentialId": firestore::s("C-OLD"),
            "pubX": firestore::s("x"),
            "pubY": firestore::s("y"),
            "signCount": { "integerValue": "0" },
            "verified": firestore::b(true),
            "disabled": firestore::b(matches!(cmd, Cmd::EnableAccount)),
        });
        if !matches!(cmd, Cmd::MigrateCredentials) {
            account["credentialsMigrated"] = firestore::b(true);
        }
        fs.set_doc("accounts", EMAIL, account).await.unwrap();
        admin_store::grant_admin(fs, "acc-admin", "test")
            .await
            .unwrap();
        if matches!(cmd, Cmd::RevokeAdmin) {
            admin_store::grant_admin(fs, ACCOUNT, "test").await.unwrap();
        }
        dcr_store::save_client(fs, &client("rp-1")).await.unwrap();
    }

    async fn run(fs: &dyn DocumentStore, cmd: Cmd) -> Result<(), String> {
        let store = MemoryStore::default();
        match cmd {
            Cmd::Mint => mint_iat_on(
                fs,
                &dcr::IatConstraints {
                    allowed_redirect_hosts: vec!["rp.example.com".into()],
                    allowed_grant_types: vec!["authorization_code".into()],
                    profile: dcr::ClientProfile::Public,
                },
                4_000_000_000,
                false,
                "",
            )
            .await
            .map(|_| ()),
            Cmd::RevokeClient => revoke_client_on(fs, "rp-1").await.map(|_| ()),
            Cmd::SetClientScope => set_client_scope_on(fs, "rp-1", Some("openid".to_string()))
                .await
                .map(|_| ()),
            Cmd::GrantAdmin => grant_admin_on(fs, EMAIL).await.map(|_| ()),
            Cmd::RevokeAdmin => revoke_admin_on(fs, EMAIL).await.map(|_| ()),
            Cmd::DisableAccount => account_admin::disable_account(fs, &store, "cli", EMAIL)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string()),
            Cmd::EnableAccount => account_admin::enable_account(fs, "cli", EMAIL)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string()),
            Cmd::MigrateStaticClients => migrate_static_client_on(fs, &client("rp-2")).await,
            Cmd::MigrateCredentials => migrate_credentials_on(fs, EMAIL).await,
        }
    }

    /// 記録に残るはずの (action, target)。mint の target は作った IAT のハッシュ。
    async fn expected(fs: &dyn DocumentStore, cmd: Cmd) -> (&'static str, String) {
        match cmd {
            Cmd::Mint => (
                "mint_iat",
                dcr_store::list_pending_iats(fs).await.unwrap()[0]
                    .hash
                    .clone(),
            ),
            Cmd::RevokeClient => ("revoke_client", "rp-1".into()),
            Cmd::SetClientScope => ("set_client_scope", "rp-1".into()),
            Cmd::GrantAdmin => ("grant_admin", ACCOUNT.into()),
            Cmd::RevokeAdmin => ("revoke_admin", ACCOUNT.into()),
            Cmd::DisableAccount => ("disable_account", ACCOUNT.into()),
            Cmd::EnableAccount => ("enable_account", ACCOUNT.into()),
            Cmd::MigrateStaticClients => ("migrate_static_client", "rp-2".into()),
            Cmd::MigrateCredentials => ("migrate_credentials", ACCOUNT.into()),
        }
    }

    async fn snapshot(fs: &dyn DocumentStore) -> String {
        let a = registration::get_account(fs, EMAIL).await.unwrap().unwrap();
        let mut iats: Vec<String> = dcr_store::list_pending_iats(fs)
            .await
            .unwrap()
            .into_iter()
            .map(|i| i.hash)
            .collect();
        iats.sort();
        format!(
            "disabled={} migrated={:?} credentials={} admin={} rp-1={:?} rp-2={} iats={iats:?}",
            a.disabled,
            fs.get_doc("accounts", EMAIL)
                .await
                .unwrap()
                .and_then(|f| firestore::field_bool(&f, "credentialsMigrated")),
            fs.list_collection("credentials").await.unwrap().len(),
            admin_store::is_admin(fs, ACCOUNT).await.unwrap(),
            dcr_store::load_client(fs, "rp-1").await.map(|c| c.scope),
            dcr_store::load_client(fs, "rp-2").await.is_some(),
        )
    }

    #[tokio::test]
    async fn every_cli_change_leaves_one_audit_record_with_who_what_and_which() {
        for cmd in CMDS {
            let fs = FailingDocs::up();
            setup(&fs, cmd).await;
            let before = snapshot(&fs).await;
            run(&fs, cmd)
                .await
                .unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
            assert_ne!(snapshot(&fs).await, before, "{cmd:?}: 何も変わらない");
            let rows = fs.list_collection("auditLog").await.unwrap();
            assert_eq!(rows.len(), 1, "{cmd:?}: 記録が 1 件でない");
            let field = |k| {
                firestore::field_str(&rows[0].1, k)
                    .unwrap_or("")
                    .to_string()
            };
            let (action, target) = expected(&fs, cmd).await;
            assert_eq!(field("actor"), "cli", "{cmd:?}: だれが");
            assert_eq!(field("action"), action, "{cmd:?}: 何を");
            assert_eq!(field("target"), target, "{cmd:?}: どれに");
            assert_eq!(field("result"), "done", "{cmd:?}: 結果");
        }
    }

    #[tokio::test]
    async fn a_cli_change_is_refused_and_nothing_changes_when_the_audit_record_cannot_be_written() {
        for cmd in CMDS {
            let fs = FailingDocs::only("auditLog");
            setup(&fs, cmd).await;
            let before = snapshot(&fs).await;
            assert!(
                run(&fs, cmd).await.is_err(),
                "{cmd:?}: 記録を書けないのに通した"
            );
            assert_eq!(snapshot(&fs).await, before, "{cmd:?}: 状態が変わった");
        }
    }
}

#[cfg(test)]
mod verify_only_tests {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;

    /// env の表と、fetch に渡った (rs256, path) の記録を持つ。
    /// 道が "bad" で終わる版は Err を返す。
    async fn run(vars: &[(&str, &str)]) -> (Vec<String>, Vec<(bool, String)>) {
        let calls = Mutex::new(Vec::new());
        let provider = add_verify_only_keys(
            Provider::new("https://op"),
            |name| {
                vars.iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| v.to_string())
            },
            |rs256, path: String| {
                calls.lock().unwrap().push((rs256, path.clone()));
                async move {
                    if path.ends_with("bad") {
                        Err("unreadable".to_string())
                    } else {
                        Ok(json!({ "kid": format!("vo-{path}"), "kty": "EC" }))
                    }
                }
            },
        )
        .await;
        let kids = provider
            .published_jwks()
            .iter()
            .filter_map(|k| k["kid"].as_str())
            .filter(|k| k.starts_with("vo-"))
            .map(str::to_string)
            .collect();
        (kids, calls.into_inner().unwrap())
    }

    #[tokio::test]
    async fn splits_on_commas_trims_and_skips_empty_items() {
        let (kids, calls) = run(&[("KMS_ES256_VERIFY_ONLY", " k1 ,, k2 ,")]).await;
        assert_eq!(kids, ["vo-k1", "vo-k2"]);
        assert_eq!(
            calls,
            [(false, "k1".to_string()), (false, "k2".to_string())]
        );
    }

    #[tokio::test]
    async fn rs256_variable_fetches_as_rs256() {
        let (kids, calls) = run(&[
            ("KMS_ES256_VERIFY_ONLY", "e1"),
            ("KMS_RS256_VERIFY_ONLY", "r1"),
        ])
        .await;
        assert_eq!(kids, ["vo-e1", "vo-r1"]);
        assert_eq!(calls, [(false, "e1".to_string()), (true, "r1".to_string())]);
    }

    #[tokio::test]
    async fn an_unreadable_version_is_skipped_and_the_rest_still_publish() {
        let (kids, calls) = run(&[("KMS_RS256_VERIFY_ONLY", "r1,r2bad,r3")]).await;
        assert_eq!(kids, ["vo-r1", "vo-r3"]);
        assert_eq!(calls.len(), 3);
    }

    #[tokio::test]
    async fn unset_variables_add_nothing() {
        let (kids, calls) = run(&[]).await;
        assert!(kids.is_empty());
        assert!(calls.is_empty());
    }
}
