//! 人に見せる全ページと文言を、ブラウザの言語ごとに描いて確かめる。
//! 英語（en・対応外の fr・ヘッダ無し）には日本語の文字が 1 つも無く `lang="en"`、
//! 日本語（ja）には `lang="ja"` と今までの日本語の見出しが出ること。

use super::*;
#[cfg(feature = "gcp")]
use crate::firestore::Firestore;
#[cfg(feature = "gcp")]
use crate::firestore::fake_firestore;
use crate::web::i18n::has_japanese;
use std::future::Future;

const ENGLISH: [Option<&str>; 3] = [Some("en"), Some("fr"), None];

fn accept(lang: Option<&str>) -> HeaderMap {
    let mut h = HeaderMap::new();
    if let Some(l) = lang {
        h.insert(header::ACCEPT_LANGUAGE, l.parse().unwrap());
    }
    h
}

async fn body_of(resp: Response) -> String {
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn japanese_in(s: &str) -> Vec<&str> {
    s.lines().filter(|l| has_japanese(l)).collect()
}

/// HTML のページ。`ja_heading` は日本語で描いたときに出るはずの今までの見出し。
async fn check_page<F, Fut>(name: &str, ja_heading: &str, render: F)
where
    F: Fn(HeaderMap) -> Fut,
    Fut: Future<Output = String>,
{
    for lang in ENGLISH {
        let html = render(accept(lang)).await;
        assert!(
            html.contains("<html lang=\"en\">"),
            "{name} [{lang:?}]: lang=\"en\" が無い"
        );
        assert!(
            japanese_in(&html).is_empty(),
            "{name} [{lang:?}] に日本語: {:?}",
            japanese_in(&html)
        );
        assert!(
            !html.contains("[["),
            "{name} [{lang:?}]: 訳されずに残った印"
        );
    }
    let html = render(accept(Some("ja"))).await;
    assert!(
        html.contains("<html lang=\"ja\">"),
        "{name} [ja]: lang=\"ja\" が無い"
    );
    assert!(
        html.contains(ja_heading),
        "{name} [ja]: 「{ja_heading}」が無い"
    );
    assert!(!html.contains("[["), "{name} [ja]: 訳されずに残った印");
    let english = english_words_shown(&html);
    assert!(
        english.is_empty(),
        "{name} [ja] に訳されていない英語: {english:?}"
    );
}

/// 日本語の画面にそのまま出ても構わない英字の語。固有名と仕様の用語（値として出る none・openid・true・false と、
/// 日本語化の前から使っている redirect host を含む）、
/// それと管理画面のボタンに添えている操作名（「凍結（disable）」など、日本語化の前からの表記）。
const JA_ALLOWED_WORDS: &[&str] = &[
    "passkey", "Passkey", "IAT", "ID", "client", "CIBA", "Web", "iCloud", "Keychain", "scope",
    "openid", "none", "true", "false", "jwks", "kids", "redirect", "host", "delete", "enable",
    "disable", "iPhone", "Google", "PIN", "QR", "PAR", "DPoP",
];

/// 句としてだけ許すもの（client のプロファイル名）。語に分ける前に取り除く。
const JA_ALLOWED_PHRASES: &[&str] = &["Public（none）", "Confidential Secret", "Confidential Key"];

/// 画面に見える文字（タグの外の文字と placeholder・title・aria-label）のうち、英字だけでできた語。
/// メールアドレスや ID のように記号や数字を含む語はデータなので数えない。script と style の中は見ない。
fn english_words_shown(html: &str) -> Vec<String> {
    let mut shown = String::new();
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        shown.push_str(&rest[..lt]);
        shown.push(' ');
        let tag_end = rest[lt..].find('>').map_or(rest.len(), |i| lt + i + 1);
        let tag = &rest[lt..tag_end];
        for attr in ["placeholder=\"", "title=\"", "aria-label=\""] {
            if let Some(i) = tag.find(attr) {
                let v = &tag[i + attr.len()..];
                shown.push_str(&v[..v.find('"').unwrap_or(v.len())]);
                shown.push(' ');
            }
        }
        rest = &rest[tag_end..];
        for raw in ["script", "style"] {
            if tag.starts_with(&format!("<{raw}")) {
                let close = format!("</{raw}>");
                rest = rest.find(&close).map_or("", |i| &rest[i + close.len()..]);
            }
        }
    }
    shown.push_str(rest);
    for phrase in JA_ALLOWED_PHRASES {
        shown = shown.replace(phrase, " ");
    }
    shown
        .split(|c: char| c.is_whitespace() || !c.is_ascii())
        .map(|w| w.trim_matches(|c: char| ",.:;!?()（）\"'".contains(c)))
        .filter(|w| w.len() >= 2 && w.chars().all(|c| c.is_ascii_alphabetic()))
        .filter(|w| !JA_ALLOWED_WORDS.contains(w))
        .map(str::to_string)
        .collect()
}

/// ブラウザにそのまま出る素の文言。
#[cfg(feature = "gcp")]
async fn check_text<F, Fut>(name: &str, ja_text: &str, render: F)
where
    F: Fn(HeaderMap) -> Fut,
    Fut: Future<Output = String>,
{
    for lang in ENGLISH {
        let text = render(accept(lang)).await;
        assert!(
            !text.is_empty() && !has_japanese(&text),
            "{name} [{lang:?}] に日本語: {text}"
        );
        assert!(
            !text.contains("[["),
            "{name} [{lang:?}]: 訳されずに残った印"
        );
    }
    let text = render(accept(Some("ja"))).await;
    assert!(
        text.contains(ja_text),
        "{name} [ja]: 「{ja_text}」が無い: {text}"
    );
    let english = english_words_shown(&text);
    assert!(
        english.is_empty(),
        "{name} [ja] に訳されていない英語: {english:?}"
    );
}

fn plain() -> Arc<Provider> {
    Arc::new(Provider::new("https://idp.example/oidc".to_string()))
}

/// 生きている interaction "uid-1" のログイン画面。
async fn login_page(h: HeaderMap) -> String {
    let p = plain();
    p.store
        .save_interaction(crate::model::Interaction {
            uid: "uid-1".into(),
            raw_query: String::new(),
            account_id: None,
            auth_time: None,
            request_uri: None,
            browser_binding: super::browser_binding_hash("b-1"),
        })
        .await;
    let q: login::LoginQuery = serde_urlencoded::from_str("").unwrap();
    let mut ch = HeaderMap::new();
    ch.insert(
        header::COOKIE,
        format!("{}=b-1", super::browser_cookie_name("uid-1"))
            .parse()
            .unwrap(),
    );
    let jar = CookieJar::from_headers(&ch);
    body_of(login::login_form(State(p), h, jar, Path("uid-1".into()), Query(q)).await).await
}

/// 開いたまま置いたログイン画面が、切れた challenge で検証に行かないこと（10-20 に本番で 400 になった件）。
/// 先取りの期限はサーバの challenge の期限から作り、置き換え前の印を残さない。
#[tokio::test]
async fn login_page_drops_prefetched_challenge_before_the_server_expires_it() {
    let html = login_page(accept(Some("en"))).await;
    let ttl = crate::registration::CEREMONY_TTL_SECS;
    assert!(
        html.contains(&format!("const OPT_FRESH_MS=({ttl}-60)*1000;")),
        "{html}"
    );
    assert!(html.contains("let o=fresh()?cachedOpts:null;"));
    assert!(!html.contains("__CEREMONY_TTL_SECS__"));
}

/// 次の options（challenge の書き 1 回）は、確かめに失敗したときだけもらう。成功すれば画面を去るので、
/// パスキーの操作の直後にもらうと使われない challenge を書くだけになる。
#[tokio::test]
async fn login_page_fetches_next_challenge_only_after_a_failure() {
    let html = login_page(accept(Some("en"))).await;
    let start = html.find("navigator.credentials.get(").unwrap();
    let ok = html[start..].find("if(!v.ok)").unwrap() + start;
    assert!(!html[start..ok].contains("prefetch()"), "{html}");
    assert!(html.contains("function retry(){cachedOpts=null;prefetch();}"));
    assert!(html[ok..].contains(
        "location.reload();return;}retry();msgEl.textContent=await errorText(v);return;}"
    ));
    assert!(html[ok..].contains("}catch(e){\n  retry();"));
}

#[cfg(feature = "gcp")]
async fn with_firestore() -> (Arc<Provider>, Arc<Firestore>) {
    let (host, _state) = fake_firestore::spawn().await;
    let fs = Arc::new(Firestore::new_for_test("proj", host));
    let p = Provider::new("https://idp.example".to_string())
        .with_firestore(fs.clone())
        .with_store(Arc::new(crate::firestore_store::FirestoreStore::new(
            fs.clone(),
        )));
    (Arc::new(p), fs)
}

async fn login_as(p: &Provider, account_id: &str) -> CookieJar {
    let sid = Uuid::new_v4().to_string();
    p.store
        .save_session(Session {
            sid: sid.clone(),
            account_id: account_id.to_string(),
            auth_time: 0,
        })
        .await
        .unwrap();
    CookieJar::default().add(Cookie::new(SID_COOKIE, sid))
}

#[cfg(feature = "gcp")]
async fn register(fs: &Firestore, email: &str, account_id: &str) {
    let outcome = crate::webauthn::RegOutcome {
        credential_id: format!("cred-{account_id}"),
        pub_x: "x".into(),
        pub_y: "y".into(),
        sign_count: 0,
        aaguid: String::new(),
    };
    crate::registration::save_credential(fs, email, account_id, &outcome)
        .await
        .unwrap();
}

pub(super) fn client(id: &str) -> crate::model::Client {
    crate::model::Client {
        client_id: id.into(),
        redirect_uris: vec!["https://rp.example.com/cb".into()],
        post_logout_redirect_uris: vec![],
        initiate_login_uri: None,
        token_endpoint_auth_method: "none".into(),
        client_secret: None,
        grant_types: vec!["authorization_code".into()],
        dpop_bound: true,
        jwks: vec![],
        jwks_uri: None,
        require_par: false,
        require_pkce: true,
        id_token_signed_response_alg: None,
        scope: None,
    }
}

/// 管理者 me、一般利用者 u（凍結）、管理者 boss（凍結）、一般利用者 active を持つ Firestore。
#[cfg(feature = "gcp")]
async fn admin_world() -> (Arc<Provider>, Arc<Firestore>) {
    let (p, fs) = with_firestore().await;
    register(&fs, "me@example.com", "acc-me").await;
    register(&fs, "u@example.com", "acc-u").await;
    register(&fs, "boss@example.com", "acc-boss").await;
    register(&fs, "active@example.com", "acc-active").await;
    crate::admin_store::grant_admin(&*fs, "acc-me", "cli")
        .await
        .unwrap();
    crate::admin_store::grant_admin(&*fs, "acc-boss", "cli")
        .await
        .unwrap();
    crate::account_admin::disable_account(
        &*fs,
        &crate::firestore_store::FirestoreStore::new(fs.clone()),
        "acc-me",
        "u@example.com",
    )
    .await
    .unwrap();
    crate::account_admin::disable_account(
        &*fs,
        &crate::firestore_store::FirestoreStore::new(fs.clone()),
        "acc-me",
        "boss@example.com",
    )
    .await
    .unwrap();
    (p, fs)
}

#[tokio::test]
async fn sign_in_and_demo_pages_follow_the_browser_language() {
    check_page("login", "パスキーでログイン", |h| async move {
        login_page(h).await
    })
    .await;
    check_page("demo_start", "パスキーでログイン", |h| async move {
        pages::demo_start(State(plain()), h).await.0
    })
    .await;
    check_page("demo_callback", "ログイン処理中…", |h| async move {
        pages::demo_callback(State(plain()), h).await.0
    })
    .await;
    check_page("logged out", "ログアウトしました", |h| async move {
        let q: oidc::EndSessionQuery = serde_urlencoded::from_str("").unwrap();
        body_of(oidc::end_session(State(plain()), h, CookieJar::default(), Query(q)).await).await
    })
    .await;
}

#[tokio::test]
async fn the_profile_page_keeps_its_japanese_labels_in_japanese() {
    let html = pages::demo_callback(State(plain()), accept(Some("ja")))
        .await
        .0;
    for ja in [
        "'<h1>プロフィール</h1>",
        "{male:'男性'",
        "field('氏名',p.name)",
        "承認（パスキー）",
        "'セッションが切れました。再度ログインしてください。'",
    ] {
        assert!(html.contains(ja), "{ja}");
    }
    let en = pages::demo_callback(State(plain()), accept(Some("en-US")))
        .await
        .0;
    for text in [
        "'<h1>Profile</h1>",
        "{male:'Male'",
        "field('Name',p.name)",
        "Approve (passkey)",
    ] {
        assert!(en.contains(text), "{text}");
    }
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn registration_pages_follow_the_browser_language() {
    check_page("signup form", "ユーザー登録", |h| async move {
        register::register_form(State(plain()), h, Query(Default::default()))
            .await
            .0
    })
    .await;
    check_page("signup sent", "確認メールを送信しました", |h| async move {
        let (p, _fs) = with_firestore().await;
        let form = Form(serde_urlencoded::from_str("email=new%40example.com").unwrap());
        body_of(register::register_submit(State(p), h, CookieJar::default(), form).await).await
    })
    .await;
    check_page(
        "passkey registration (mail link)",
        "パスキーを作成",
        |h| async move {
            let q = serde_urlencoded::from_str("t=abc").unwrap();
            body_of(
                register::magic_redirect(State(plain()), h, CookieJar::default(), Query(q)).await,
            )
            .await
        },
    )
    .await;
    check_page(
        "passkey registration (web form)",
        "パスキーを作成",
        |h| async move {
            let q = serde_urlencoded::from_str("token=abc").unwrap();
            body_of(register::verify_form(State(plain()), h, CookieJar::default(), Query(q)).await)
                .await
        },
    )
    .await;
    check_page("invite expired", "この招待は使えません", |h| async move {
        let (p, _fs) = with_firestore().await;
        let q = serde_urlencoded::from_str("t=nope").unwrap();
        body_of(register::invite_page(State(p), h, CookieJar::default(), Query(q)).await).await
    })
    .await;
    let ja = body_of(
        register::magic_redirect(
            State(plain()),
            accept(Some("ja")),
            CookieJar::default(),
            Query(serde_urlencoded::from_str("t=a").unwrap()),
        )
        .await,
    )
    .await;
    assert!(
        ja.contains("NAME_REQUIRED?'氏名（必須）':'氏名（任意）'"),
        "氏名の必須・任意の表示は今までと同じ文字列"
    );
}

#[tokio::test]
async fn the_ciba_approval_page_follows_the_browser_language() {
    check_page(
        "ciba (signed out)",
        "承認するには、もう一度ログインしてください。",
        |h| async move {
            body_of(ciba::ciba_pending(State(plain()), h, CookieJar::default()).await).await
        },
    )
    .await;
    check_page(
        "ciba (nothing pending)",
        "保留中の要求はありません。",
        |h| async move {
            let p = plain();
            let jar = login_as(&p, "acc-1").await;
            body_of(ciba::ciba_pending(State(p), h, jar).await).await
        },
    )
    .await;
    check_page("ciba (one pending)", "承認（パスキー）", |h| async move {
        let p = plain();
        p.ciba
            .create("client-1", "acc-1", "openid", "order-100", None)
            .await
            .unwrap();
        let jar = login_as(&p, "acc-1").await;
        body_of(ciba::ciba_pending(State(p), h, jar).await).await
    })
    .await;
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn admin_pages_follow_the_browser_language() {
    let (p, fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let (p, jar, fsr) = (&p, &jar, fs.as_ref());

    check_page("admin home", "管理コンソール", |h| async move {
        body_of(admin::admin_home(State(p.clone()), h, jar.clone()).await).await
    })
    .await;
    check_page("users", "登録日", |h| async move {
        body_of(admin::users_list(State(p.clone()), h, jar.clone()).await).await
    })
    .await;
    for (account, ja) in [
        (
            "acc-me",
            "自分自身は凍結できません（セッションが即座に失効するため）。",
        ),
        ("acc-active", "このアカウントを凍結しますか？"),
        ("acc-u", "このアカウントを完全に削除しますか？"),
        ("acc-boss", "管理者は削除できません（先に管理者を剥奪）。"),
    ] {
        check_page(&format!("user {account}"), ja, |h| async move {
            body_of(
                admin::user_detail(State(p.clone()), h, jar.clone(), Path(account.to_string()))
                    .await,
            )
            .await
        })
        .await;
    }
    check_page("audit", "監査ログ（直近2件）", |h| async move {
        body_of(admin::audit_list(State(p.clone()), h, jar.clone()).await).await
    })
    .await;

    let mut client = client("rp-1");
    crate::dcr_store::save_client(&*fs, &client).await.unwrap();
    client.client_id = "rp-2".into();
    client.post_logout_redirect_uris = vec!["https://rp.example.com/".into()];
    client.client_secret = Some("hash".into());
    crate::dcr_store::save_client(&*fs, &client).await.unwrap();
    check_page("clients", "認証方式", |h| async move {
        body_of(admin::clients_list(State(p.clone()), h, jar.clone()).await).await
    })
    .await;
    for (id, ja) in [
        (
            "rp-1",
            "（なし。このクライアントはログアウト後の戻り先を持ちません）",
        ),
        ("rp-2", "設定済み"),
    ] {
        check_page(&format!("client {id}"), ja, |h| async move {
            body_of(
                admin::client_detail(State(p.clone()), h, jar.clone(), Path(id.to_string())).await,
            )
            .await
        })
        .await;
    }

    let constraints = crate::dcr::IatConstraints {
        allowed_redirect_hosts: vec!["rp.example.com".into()],
        allowed_grant_types: vec!["authorization_code".into()],
        profile: crate::dcr::ClientProfile::Public,
    };
    crate::dcr_store::put_iat(&*fs, "h-live", &constraints, now() + 3600, false)
        .await
        .unwrap();
    crate::dcr_store::put_iat(&*fs, "h-old", &constraints, 1, false)
        .await
        .unwrap();
    check_page("iats", "未消費のIAT", |h| async move {
        body_of(admin::iats_pending_list(State(p.clone()), h, jar.clone()).await).await
    })
    .await;
    check_page("mint form", "IATを新規発行", |h| async move {
        body_of(admin::iat_mint_form(State(p.clone()), h, jar.clone()).await).await
    })
    .await;
    check_page("flash gone", "表示済みです", |h| async move {
        body_of(admin::iat_show_once(State(p.clone()), h, jar.clone(), Path("none".into())).await)
            .await
    })
    .await;
    for (expires_at, ja) in [(now() + 300, "IATを発行しました"), (1, "期限切れ")] {
        check_page("flash", ja, |h| async move {
            let flash = Uuid::new_v4().to_string();
            let doc = serde_json::json!({
                "raw_token": crate::firestore::s("raw"),
                "expires_at": crate::firestore::int(expires_at),
                "minted_by": crate::firestore::s("acc-me"),
            });
            fsr.set_doc("adminIatFlash", &flash, doc).await.unwrap();
            body_of(admin::iat_show_once(State(p.clone()), h, jar.clone(), Path(flash)).await).await
        })
        .await;
    }
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn giving_up_admin_rights_shows_a_page_in_the_browser_language() {
    check_page(
        "gave up admin",
        "管理者権限を放棄しました",
        |h| async move {
            let (p, fs) = admin_world().await;
            let jar = login_as(&p, "acc-me").await;
            crate::account_admin::enable_account(&*fs, "cli", "boss@example.com")
                .await
                .unwrap();
            body_of(admin::user_revoke_admin(State(p), h, jar, Path("acc-me".into())).await).await
        },
    )
    .await;
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn admin_messages_follow_the_browser_language() {
    let (p, fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let (p, jar) = (&p, &jar);

    check_text(
        "disable self",
        "自分自身は凍結できません",
        |h| async move {
            body_of(
                admin::user_disable(State(p.clone()), h, jar.clone(), Path("acc-me".into())).await,
            )
            .await
        },
    )
    .await;
    check_text(
        "delete admin",
        "管理者は削除できません。先に管理者を剥奪してください",
        |h| async move {
            body_of(
                admin::user_delete(State(p.clone()), h, jar.clone(), Path("acc-boss".into())).await,
            )
            .await
        },
    )
    .await;
    check_text(
        "delete active",
        "凍結していないアカウントは削除できません。先に凍結してください",
        |h| async move {
            body_of(
                admin::user_delete(State(p.clone()), h, jar.clone(), Path("acc-active".into()))
                    .await,
            )
            .await
        },
    )
    .await;
    let mint = |form: &'static str| {
        move |h: HeaderMap| async move {
            let form = Form(serde_urlencoded::from_str(form).unwrap());
            body_of(admin::iat_mint_submit(State(p.clone()), h, jar.clone(), form).await).await
        }
    };
    check_text(
        "mint without hosts",
        "redirect host を最低1つ指定してください",
        mint("profile=public&redirect_hosts=+&ttl_hours=1"),
    )
    .await;
    check_text(
        "mint with a long ttl",
        "ttl_hours は1〜8760（365日）の範囲で指定してください",
        mint("profile=public&redirect_hosts=rp.example.com&ttl_hours=9000"),
    )
    .await;

    crate::dcr_store::save_client(&*fs, &client("rp-1"))
        .await
        .unwrap();
    check_text(
        "foreign return address",
        "同じホストにしてください: evil.example.net",
        |h| {
            let p = p.clone();
            let jar = jar.clone();
            async move {
                let form = Form(
                    serde_urlencoded::from_str(
                        "post_logout_redirect_uris=https%3A%2F%2Fevil.example.net%2F",
                    )
                    .unwrap(),
                );
                let resp =
                    admin::client_set_post_logout(State(p), h, jar, Path("rp-1".into()), form)
                        .await;
                assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
                body_of(resp).await
            }
        },
    )
    .await;

    let set_entry = |value: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        move |h| async move {
            let form =
                Form(serde_urlencoded::from_str(&format!("initiate_login_uri={value}")).unwrap());
            admin::client_set_initiate_login(State(p), h, jar, Path("rp-1".into()), form).await
        }
    };
    check_text(
        "foreign sign-in start address",
        "同じホストにしてください: evil.example.net",
        |h| {
            let f = set_entry("https%3A%2F%2Fevil.example.net%2Flogin");
            async move {
                let resp = f(h).await;
                assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
                body_of(resp).await
            }
        },
    )
    .await;
    let resp = set_entry("+https%3A%2F%2Frp.example.com%2Fauth%2Flogin+")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    let stored = crate::dcr_store::load_client(&*fs, "rp-1").await.unwrap();
    assert_eq!(
        stored.initiate_login_uri.as_deref(),
        Some("https://rp.example.com/auth/login")
    );
    let resp = set_entry("")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        crate::dcr_store::load_client(&*fs, "rp-1")
            .await
            .unwrap()
            .initiate_login_uri
            .is_none()
    );
}

/// 秘密を消す: client_secret_basic（と空の既定）の client ではボタンを出さず、POST も断って秘密を残す。
/// 秘密で入らない client ではボタンを出し、消すと None で保存される。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn admin_removes_a_secret_only_from_clients_that_do_not_sign_in_with_it() {
    let (p, fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let (p, jar) = (&p, &jar);
    let detail = |id: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        async move {
            body_of(admin::client_detail(State(p), accept(Some("en")), jar, Path(id.into())).await)
                .await
        }
    };
    let clear = |id: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        move |h| async move { admin::client_clear_secret(State(p), h, jar, Path(id.into())).await }
    };
    for (id, method) in [("rp-basic", "client_secret_basic"), ("rp-default", "")] {
        let mut c = client(id);
        c.token_endpoint_auth_method = method.into();
        c.client_secret = Some("hash".into());
        crate::dcr_store::save_client(&*fs, &c).await.unwrap();
        assert!(!detail(id).await.contains("clear-secret"), "{id}");
        check_text(
            &format!("clear the secret of {id}"),
            "秘密は消せません",
            |h| {
                let f = clear(id);
                async move {
                    let resp = f(h).await;
                    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
                    body_of(resp).await
                }
            },
        )
        .await;
        assert!(
            crate::dcr_store::load_client(&*fs, id)
                .await
                .unwrap()
                .client_secret
                .is_some(),
            "{id}"
        );
    }
    let mut jwt = client("rp-jwt");
    jwt.token_endpoint_auth_method = "private_key_jwt".into();
    jwt.client_secret = Some("hash".into());
    crate::dcr_store::save_client(&*fs, &jwt).await.unwrap();
    assert!(
        detail("rp-jwt")
            .await
            .contains("/admin/clients/rp-jwt/clear-secret")
    );
    let resp = clear("rp-jwt")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        crate::dcr_store::load_client(&*fs, "rp-jwt")
            .await
            .unwrap()
            .client_secret
            .is_none()
    );
    assert!(!detail("rp-jwt").await.contains("clear-secret"));
}

/// require_par の切り替え: true か false だけを受け、保存し、ボタンの文言が今の値に合う。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn admin_switches_require_par_for_a_client() {
    let (p, fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let (p, jar) = (&p, &jar);
    let detail = |id: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        async move {
            body_of(admin::client_detail(State(p), accept(Some("en")), jar, Path(id.into())).await)
                .await
        }
    };
    let mut jwt = client("rp-jwt");
    jwt.token_endpoint_auth_method = "private_key_jwt".into();
    crate::dcr_store::save_client(&*fs, &jwt).await.unwrap();
    let set_par = |value: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        move |h| async move {
            let form = Form(serde_urlencoded::from_str(&format!("require_par={value}")).unwrap());
            admin::client_set_require_par(State(p), h, jar, Path("rp-jwt".into()), form).await
        }
    };
    check_text(
        "require_par that is not a boolean",
        "require_par は true か false",
        |h| {
            let f = set_par("yes");
            async move {
                let resp = f(h).await;
                assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
                body_of(resp).await
            }
        },
    )
    .await;
    assert!(detail("rp-jwt").await.contains("Require PAR"));
    let resp = set_par("true")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        crate::dcr_store::load_client(&*fs, "rp-jwt")
            .await
            .unwrap()
            .require_par
    );
    assert!(detail("rp-jwt").await.contains("Stop requiring PAR"));
    let resp = set_par("false")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        !crate::dcr_store::load_client(&*fs, "rp-jwt")
            .await
            .unwrap()
            .require_par
    );
}

/// dpop_bound の切り替え: true か false だけを受け、保存し、ボタンの文言が今の値に合う。
/// 必須にするときだけ、DPoP を送らない client が入れなくなることを確かめる。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn admin_switches_dpop_bound_for_a_client() {
    let (p, fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let (p, jar) = (&p, &jar);
    let detail = |id: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        async move {
            body_of(admin::client_detail(State(p), accept(Some("en")), jar, Path(id.into())).await)
                .await
        }
    };
    let mut jwt = client("rp-jwt");
    jwt.token_endpoint_auth_method = "private_key_jwt".into();
    jwt.dpop_bound = false;
    crate::dcr_store::save_client(&*fs, &jwt).await.unwrap();
    let set_dpop = |value: &'static str| {
        let p = p.clone();
        let jar = jar.clone();
        move |h| async move {
            let form = Form(serde_urlencoded::from_str(&format!("dpop_bound={value}")).unwrap());
            admin::client_set_dpop_bound(State(p), h, jar, Path("rp-jwt".into()), form).await
        }
    };
    check_text(
        "dpop_bound that is not a boolean",
        "dpop_bound は true か false",
        |h| {
            let f = set_dpop("yes");
            async move {
                let resp = f(h).await;
                assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
                body_of(resp).await
            }
        },
    )
    .await;
    let off = detail("rp-jwt").await;
    assert!(off.contains("Require DPoP"));
    assert!(off.contains("can no longer sign in"));
    let resp = set_dpop("true")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        crate::dcr_store::load_client(&*fs, "rp-jwt")
            .await
            .unwrap()
            .dpop_bound
    );
    let on = detail("rp-jwt").await;
    assert!(on.contains("Stop requiring DPoP"));
    assert!(!on.contains("can no longer sign in"));
    let resp = set_dpop("false")(accept(Some("ja"))).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert!(
        !crate::dcr_store::load_client(&*fs, "rp-jwt")
            .await
            .unwrap()
            .dpop_bound
    );
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn the_last_admin_message_follows_the_browser_language() {
    check_text(
        "revoke last admin",
        "最後の管理者は剥奪できません",
        |h| async move {
            let (p, fs) = with_firestore().await;
            crate::admin_store::grant_admin(&*fs, "acc-only", "cli")
                .await
                .unwrap();
            let jar = login_as(&p, "acc-only").await;
            body_of(admin::user_revoke_admin(State(p), h, jar, Path("acc-only".into())).await).await
        },
    )
    .await;
}

#[test]
fn mails_follow_the_browser_language_and_are_bilingual_without_one() {
    type Mail = fn(Option<Lang>) -> (String, String);
    let mails: [(&str, Mail, &str); 2] = [
        (
            "verification",
            |l| crate::mailer::verification_mail("https://idp.example/r?t=abc", l),
            "メールアドレス確認",
        ),
        (
            "already registered",
            |l| crate::mailer::already_registered_mail("a@example.com", l),
            "既に登録済みです",
        ),
    ];
    for (name, mail, ja_heading) in mails {
        let (subject, html) = mail(Some(Lang::En));
        assert!(
            !has_japanese(&subject) && !has_japanese(&html),
            "{name}: 英語のメールに日本語: {subject} {html}"
        );
        assert!(subject.starts_with("[rust-idp] "), "{name}: {subject}");
        assert!(!html.contains("[["), "{name}");

        let (subject, html) = mail(Some(Lang::Ja));
        assert!(subject.starts_with("【rust-idp】"), "{name}: {subject}");
        assert!(html.contains(ja_heading), "{name}");

        let (subject, html) = mail(None);
        let (ja_subject, ja_html) = mail(Some(Lang::Ja));
        let (en_subject, en_html) = mail(Some(Lang::En));
        assert_eq!(subject, format!("{ja_subject} / {en_subject}"), "{name}");
        let (ja_idx, en_idx) = (
            html.find(&ja_html).expect("日本語の段"),
            html.find(&en_html).expect("英語の段"),
        );
        assert!(ja_idx < en_idx, "{name}: 日本語の段が先");
    }
    let (_, html) = crate::mailer::already_registered_mail("a@example.com", Some(Lang::Ja));
    assert!(
        html.contains(
            "このメールアドレス (<strong>a@example.com</strong>) は既に登録されています。"
        ),
        "今までの日本語と同じ並び"
    );
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn the_admin_navigation_and_badges_follow_the_browser_language() {
    let (p, _fs) = admin_world().await;
    let jar = login_as(&p, "acc-me").await;
    let html = body_of(admin::users_list(State(p), accept(Some("ja")), jar).await).await;
    for ja in [
        "<title>ユーザー</title>",
        ">ユーザー</a>",
        ">監査ログ</a>",
        ">ログアウト</button>",
        "<h1>ユーザー（4）</h1>",
        "<th>メールアドレス</th>",
        ">凍結中</span>",
        ">有効</span>",
        ">管理者</span>",
    ] {
        assert!(html.contains(ja), "「{ja}」が無い");
    }
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn passkey_pages_translate_the_api_failures_they_show() {
    let login = |h| async move { login_page(h).await };
    let en = login(accept(Some("en"))).await;
    assert!(en.contains("'account disabled':'This account is disabled.'"));
    assert!(en.contains("msgEl.textContent=await errorText(v)"));
    let ja = login(accept(Some("ja"))).await;
    assert!(ja.contains("'account disabled':'このアカウントは凍結されています。'"));

    check_text(
        "signup invalid email",
        "正しいメールアドレスを入力してください。",
        |h| async move {
            let (p, _fs) = with_firestore().await;
            let form = Form(serde_urlencoded::from_str("email=not-an-email").unwrap());
            body_of(register::register_submit(State(p), h, CookieJar::default(), form).await).await
        },
    )
    .await;
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn sign_in_and_admin_refusals_follow_the_browser_language() {
    check_text(
        "admin whoami without sign-in",
        "ログインしてください。",
        |h| async move {
            let (p, _fs) = with_firestore().await;
            body_of(admin::whoami(State(p), h, CookieJar::default()).await).await
        },
    )
    .await;
    check_text(
        "admin without Firestore",
        "管理コンソールは使えません。",
        |h| async move {
            let p = plain();
            let jar = login_as(&p, "acc-1").await;
            body_of(admin::users_list(State(p), h, jar).await).await
        },
    )
    .await;
    check_text(
        "resume of an unknown sign-in",
        "最初からやり直してください",
        |h| async move {
            let q = HashMap::from([("uid".to_string(), "missing".to_string())]);
            body_of(oidc::authorize_resume(State(plain()), h, CookieJar::default(), Query(q)).await)
                .await
        },
    )
    .await;
    check_text(
        "cancel of an unknown sign-in",
        "最初からやり直してください",
        |h| async move {
            body_of(
                oidc::authorize_cancel(
                    State(plain()),
                    h,
                    CookieJar::default(),
                    Path("missing".into()),
                )
                .await,
            )
            .await
        },
    )
    .await;
}

/// 英語は sign in / sign out、日本語はログイン / ログアウト。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn sign_in_and_sign_out_are_worded_the_same_everywhere() {
    for (lang, expected) in [
        (
            Some("en"),
            [
                "<title>Sign in</title>",
                "Sign in with a passkey",
                "You have signed out",
                ">Sign out</button>",
            ],
        ),
        (
            Some("ja"),
            [
                "<title>ログイン</title>",
                "パスキーでログイン",
                "ログアウトしました",
                ">ログアウト</button>",
            ],
        ),
    ] {
        let login = login_page(accept(lang)).await;
        let q: oidc::EndSessionQuery = serde_urlencoded::from_str("").unwrap();
        let logged_out = body_of(
            oidc::end_session(State(plain()), accept(lang), CookieJar::default(), Query(q)).await,
        )
        .await;
        let (p, _fs) = admin_world().await;
        let jar = login_as(&p, "acc-me").await;
        let admin = body_of(admin::users_list(State(p), accept(lang), jar).await).await;
        let all = format!("{login}{logged_out}{admin}");
        for e in expected {
            assert!(all.contains(e), "[{lang:?}] 「{e}」が無い");
        }
        let lower = all.to_lowercase();
        for bad in [
            "log in",
            "log out",
            "logged",
            ">login",
            ">logout",
            "サインイン",
            "サインアウト",
        ] {
            assert!(!lower.contains(bad), "[{lang:?}] 「{bad}」が出ている");
        }
    }
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn protocol_errors_shown_in_the_browser_follow_the_browser_language() {
    let authorize = |query: &'static str| {
        move |h| async move {
            body_of(
                oidc::authorize(
                    State(plain()),
                    h,
                    CookieJar::default(),
                    RawQuery(Some(query.to_string())),
                )
                .await,
            )
            .await
        }
    };
    check_text(
        "authorize with an unknown client",
        "このアプリは登録されていません。アプリの提供元にお問い合わせください。（エラーコード: invalid_client）",
        authorize("client_id=nope&redirect_uri=https%3A%2F%2Frp.example.com%2Fcb&response_type=code"),
    )
    .await;
    check_text(
        "authorize without a client",
        "アプリからの要求に問題があります。アプリの提供元にお問い合わせください。（エラーコード: invalid_request）",
        authorize("response_type=code"),
    )
    .await;
    check_text(
        "authorize with a pushed request when PAR is unavailable",
        "問題が起きました。もう一度お試しください。（エラーコード: server_error）",
        authorize("client_id=nope&request_uri=urn%3Aietf%3Aparams%3Aoauth%3Arequest_uri%3Aabcdefghijklmnopqrstuvwxyz"),
    )
    .await;
    check_text(
        "authorize with an unknown pushed request",
        "アプリからの要求を確認できませんでした。アプリからやり直してください。（エラーコード: invalid_request_uri）",
        |h| async move {
            let (p, _fs) = with_firestore().await;
            body_of(
                oidc::authorize(
                    State(p),
                    h,
                    CookieJar::default(),
                    RawQuery(Some("client_id=nope&request_uri=urn%3Aietf%3Aparams%3Aoauth%3Arequest_uri%3Aabcdefghijklmnopqrstuvwxyz".to_string())),
                )
                .await,
            )
            .await
        },
    )
    .await;
    check_text(
        "sign-out to an unregistered address",
        "ログアウト後の戻り先がこのアプリに登録されていません。",
        |h| async move {
            let q: oidc::EndSessionQuery = serde_urlencoded::from_str(
                "client_id=nope&post_logout_redirect_uri=https%3A%2F%2Fevil.example.net%2F",
            )
            .unwrap();
            body_of(oidc::end_session(State(plain()), h, CookieJar::default(), Query(q)).await)
                .await
        },
    )
    .await;
    check_text("unknown page", "ページが見つかりません", |h| async move {
        body_of(
            log_unmatched(axum::http::Method::GET, "/nope".parse().unwrap(), h)
                .await
                .into_response(),
        )
        .await
    })
    .await;
}

// 障害は 500、要求の不備は 400 で返し、en でも文そのものを固定する。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn protocol_errors_keep_their_status_and_english_text() {
    let call = |p: Arc<Provider>, query: &str| {
        let mut h = HeaderMap::new();
        h.insert(header::ACCEPT_LANGUAGE, "en".parse().unwrap());
        oidc::authorize(
            State(p),
            h,
            CookieJar::default(),
            RawQuery(Some(query.to_string())),
        )
    };
    let urn = "request_uri=urn%3Aietf%3Aparams%3Aoauth%3Arequest_uri%3Aabcdefghijklmnopqrstuvwxyz";
    let resp = call(plain(), urn).await;
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body_of(resp).await,
        "Something went wrong. Please try again. (error code: server_error)"
    );
    let (p, _fs) = with_firestore().await;
    let resp = call(p, urn).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_of(resp).await,
        "The request from the app could not be verified. Please start again from the app. (error code: invalid_request_uri)"
    );
    let resp = call(
        plain(),
        "client_id=nope&redirect_uri=https%3A%2F%2Frp.example.com%2Fcb&response_type=code",
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_of(resp).await,
        "This app is not registered. Please contact the app provider. (error code: invalid_client)"
    );
}

// 本番は /oidc の下に置くので、その構成でも未知のパスにブラウザの言語で応える。
#[tokio::test]
async fn unknown_path_under_the_base_path_is_answered_in_the_browser_language() {
    let app = router(Provider::new("https://idp.example/oidc".to_string()).with_base_path("/oidc"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    for (lang, expected) in [("en", "Page not found"), ("ja", "ページが見つかりません")]
    {
        let resp = crate::http::client()
            .get(format!("http://{addr}/oidc/nope"))
            .header("accept-language", lang)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 404);
        assert_eq!(resp.text().await.unwrap(), expected);
    }
}

// 途中で切れたリンクや型に合わないフォームの値でも、axum の英語の説明を出さずにブラウザの言語で応える。
#[tokio::test]
async fn broken_links_and_bad_form_values_are_answered_in_the_browser_language() {
    let app = router(Provider::new("https://idp.example/oidc".to_string()).with_base_path("/oidc"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let link_en = "This link is incomplete. Please open the link in the email again.";
    let link_ja = "リンクが途中で切れています。メールのリンクを開き直してください。";
    let form_en = "Some of the entered values are invalid. Please check them and try again.";
    let form_ja = "入力内容に誤りがあります。確認してもう一度お試しください。";
    let addr_en = "The URL of this page is not valid. Please check the link and try again.";
    let addr_ja = "このページの URL が正しくありません。リンクを確認してもう一度お試しください。";
    for (lang, link, form, bad_addr) in [
        ("en", link_en, form_en, addr_en),
        ("ja", link_ja, form_ja, addr_ja),
    ] {
        for path in [
            "/r?t=a&t=b",
            "/oidc/end-session?state=x&state=y",
            "/oidc/login/%FF",
        ] {
            let resp = crate::http::client()
                .get(format!("http://{addr}{path}"))
                .header("accept-language", lang)
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status().as_u16(), 400, "{path}");
            assert_eq!(resp.text().await.unwrap(), bad_addr, "{path}");
        }
        let resp = crate::http::client()
            .get(format!("http://{addr}/oidc/admin/whoami"))
            .header("accept-language", lang)
            .send()
            .await
            .unwrap();
        let whoami = resp.text().await.unwrap();
        assert_eq!(has_japanese(&whoami), lang == "ja", "{whoami}");
        // 招待は token が無くても axum の英語の説明を出さない。ここは Firestore が無いので汎用の文になる。
        let resp = crate::http::client()
            .get(format!("http://{addr}/oidc/invite"))
            .header("accept-language", lang)
            .send()
            .await
            .unwrap();
        let invite = resp.text().await.unwrap();
        assert!(!invite.contains("deserialize"), "{invite}");
        assert_eq!(has_japanese(&invite), lang == "ja", "{invite}");
        for path in ["/r", "/oidc/signup/verify"] {
            let resp = crate::http::client()
                .get(format!("http://{addr}{path}"))
                .header("accept-language", lang)
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status().as_u16(), 400, "{path}");
            assert_eq!(resp.text().await.unwrap(), link, "{path}");
        }
        // ステータスは axum の決めた 422 のまま返す。
        for (path, body, status) in [
            ("/oidc/signup", "", 422),
            (
                "/oidc/admin/iats/new",
                "profile=public&redirect_hosts=rp.example.com&ttl_hours=",
                422,
            ),
            ("/oidc/admin/clients/rp-1/post-logout", "", 422),
            ("/oidc/admin/iats/abc/revoke", "", 422),
        ] {
            let resp = crate::http::client()
                .post(format!("http://{addr}{path}"))
                .header("accept-language", lang)
                .header("origin", "https://idp.example")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(body)
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status().as_u16(), status, "{path}");
            assert_eq!(resp.text().await.unwrap(), form, "{path}");
        }
    }
}

// 画面の JS は、サーバーやアプリから来た英語の説明をそのまま見せない。
#[tokio::test]
async fn scripts_do_not_show_english_details_from_the_server() {
    let en = pages::demo_callback(State(plain()), accept(Some("en")))
        .await
        .0;
    let ja = pages::demo_callback(State(plain()), accept(Some("ja")))
        .await
        .0;
    assert!(en.contains("fail('Sign-in could not be completed. (error code: {code})'.replace('{code}',()=>q.get('error')))"));
    assert!(ja.contains("fail('ログインできませんでした。（エラーコード: {code}）'.replace('{code}',()=>q.get('error')))"));
    assert!(en.contains("console.error(t);return 'Something went wrong. Please try again.';"));
    assert!(ja.contains("console.error(t);return '問題が起きました。もう一度お試しください。';"));
    for html in [&en, &ja] {
        assert!(!html.contains("SERVER_ERRORS[k]:t"));
        assert!(!html.contains("+(q.get('error_description')"));
    }
}

// 差し替えるのは axum の取り出しの失敗だけで、自前の 4xx と RP 向けの応答は本文もヘッダもそのまま通す。
#[tokio::test]
async fn own_errors_and_rp_facing_rejections_pass_through_unchanged() {
    let app = router(Provider::new("https://idp.example/oidc".to_string()).with_base_path("/oidc"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = crate::http::client();

    let resp = client
        .post(format!("http://{addr}/oidc/token"))
        .header("accept-language", "ja")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=bogus")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 400);
    assert_eq!(resp.headers()["content-type"], "application/json");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["error"].is_string(), "{body}");

    let resp = client
        .post(format!("http://{addr}/oidc/token"))
        .header("accept-language", "ja")
        .header("content-type", "text/plain")
        .body("grant_type=bogus")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 415);
    assert!(
        resp.text()
            .await
            .unwrap()
            .starts_with("Form requests must have")
    );
}

/// 期限切れのログイン画面: 入口のある client ならそこへ iss つきで送り直し、
/// 入口の無い client・client_id の無い URL では期限切れを画面の言語で伝える。
#[tokio::test]
async fn expired_sign_in_is_sent_back_to_the_client_login_entry() {
    let mut with_entry = client("rp-entry");
    with_entry.initiate_login_uri = Some("https://rp.example.com/auth/login".into());
    let p = Arc::new(
        Provider::new("https://idp.example/oidc".to_string())
            .with_client(with_entry)
            .with_client(client("rp-plain")),
    );
    let open = |query: &'static str, lang: Option<&'static str>| {
        let p = p.clone();
        async move {
            let q: login::LoginQuery = serde_urlencoded::from_str(query).unwrap();
            login::login_form(
                State(p),
                accept(lang),
                CookieJar::default(),
                Path("gone".into()),
                Query(q),
            )
            .await
        }
    };

    let r = open("client_id=rp-entry", Some("ja")).await;
    assert_eq!(r.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        r.headers()[header::LOCATION],
        "https://rp.example.com/auth/login?iss=https%3A%2F%2Fidp.example%2Foidc"
    );

    for (query, lang, want) in [
        (
            "client_id=rp-plain",
            Some("ja"),
            "ログインの有効期限が切れました。最初からやり直してください。",
        ),
        (
            "client_id=unknown",
            Some("en"),
            "This sign-in has expired. Please start again.",
        ),
        (
            "",
            Some("en"),
            "This sign-in has expired. Please start again.",
        ),
    ] {
        let r = open(query, lang).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(body_of(r).await, want, "{query}");
    }
}

/// authorize が案内するログイン画面の URL に client_id が載り、期限切れの後もそれで
/// 入口へ送り直せる（interaction は掃除されて client を引けなくなるため）。
#[tokio::test]
async fn authorize_puts_the_client_on_the_sign_in_url_for_after_expiry() {
    let mut c = client("rp-entry");
    c.initiate_login_uri = Some("https://rp.example.com/auth/login".into());
    let app = router(
        Provider::new("https://idp.example/oidc".to_string())
            .with_base_path("/oidc")
            .with_client(c),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let http = crate::http::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();

    let resp = http
        .get(format!(
            "http://{addr}/oidc/authorize?response_type=code&client_id=rp-entry\
             &redirect_uri=https%3A%2F%2Frp.example.com%2Fcb&scope=openid&state=s&nonce=n\
             &code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM&code_challenge_method=S256"
        ))
        .send()
        .await
        .unwrap();
    let to = resp.headers()[reqwest::header::LOCATION]
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        to.starts_with("/oidc/login/") && to.ends_with("?client_id=rp-entry"),
        "{to}"
    );
    let ix = resp.headers()[reqwest::header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let live = http
        .get(format!("http://{addr}{to}"))
        .header("cookie", &ix)
        .send()
        .await
        .unwrap();
    assert_eq!(live.status(), 200);

    // 名前を %-符号で書いた cookie は、`__Host-` の印として読まない（別のサブドメインから植えられるため）。
    // 本物の印と並んでも、植えたほうが勝たない。
    let sign_in = |cookie: String| {
        let http = http.clone();
        let url = format!("http://{addr}{to}");
        async move {
            http.get(url)
                .header("cookie", cookie)
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap()
                .contains("passkey/verify")
        }
    };
    let (name, value) = ix.split_once('=').unwrap();
    assert!(!sign_in(format!("{}={value}", name.replacen("__", "%5F%5F", 1))).await);
    assert!(!sign_in(format!("{}={value}", name.replacen('-', "%2D", 1))).await);
    assert!(sign_in(format!("{ix}; {}=planted", name.replacen('-', "%2D", 1))).await);
    assert!(sign_in(format!("{}=planted; {ix}", name.replacen('-', "%2D", 1))).await);
    // 名前の前の Unicode の空白も、削って `__Host-` の名前にしない。
    for sp in ['\u{a0}', '\u{2000}', '\u{3000}'] {
        let planted = reqwest::header::HeaderValue::from_bytes(
            format!("{ix}; {sp}{name}=planted").as_bytes(),
        )
        .unwrap();
        let page = http
            .get(format!("http://{addr}{to}"))
            .header("cookie", planted)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(page.contains("passkey/verify"), "{sp:?}");
        let alone =
            reqwest::header::HeaderValue::from_bytes(format!("{sp}{ix}").as_bytes()).unwrap();
        let page = http
            .get(format!("http://{addr}{to}"))
            .header("cookie", alone)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(!page.contains("passkey/verify"), "{sp:?}");
    }
    // ASCII でない cookie が並んでも、本物の印は読む。見出しが 2 行に分かれて来ても、どちらの行も読む。
    let (url, h) = (format!("http://{addr}{to}"), http.clone());
    let raw =
        reqwest::header::HeaderValue::from_bytes(format!("x=\u{e9}; {ix}").as_bytes()).unwrap();
    let mixed = h
        .get(&url)
        .header("cookie", raw)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(mixed.contains("passkey/verify"), "{mixed}");
    let split = h
        .get(&url)
        .header(
            "cookie",
            format!("{}=planted", name.replacen('-', "%2D", 1)),
        )
        .header("cookie", ix.as_str());
    assert!(
        split
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap()
            .contains("passkey/verify")
    );

    // 別のブラウザ（印の cookie が無い）で同じ URL を開くと、ログイン画面の代わりに入口へのリンクを出す。
    // 自動では送らない（cookie を保存しないブラウザで回り続けないため）。
    // URL の client_id を書き換えても、リンクは interaction の要求の client の入口。
    let tampered = to.replace("client_id=rp-entry", "client_id=other");
    let elsewhere = http
        .get(format!("http://{addr}{tampered}"))
        .send()
        .await
        .unwrap();
    assert_eq!(elsewhere.status(), StatusCode::OK);
    assert!(elsewhere.headers().get(reqwest::header::LOCATION).is_none());
    let body = elsewhere.text().await.unwrap();
    assert!(
        body.contains(
            r#"href="https://rp.example.com/auth/login?iss=https%3A%2F%2Fidp.example%2Foidc""#
        ),
        "{body}"
    );
    assert!(
        !body.contains("passkey/verify"),
        "ログイン画面を出していない"
    );

    let expired = http
        .get(format!("http://{addr}/oidc/login/gone?client_id=rp-entry"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        expired.headers()[reqwest::header::LOCATION],
        "https://rp.example.com/auth/login?iss=https%3A%2F%2Fidp.example%2Foidc"
    );
}

#[cfg(feature = "gcp")]
#[tokio::test]
async fn the_account_page_is_in_the_viewers_language() {
    let (p, fs) = with_firestore().await;
    register(&fs, "u@example.com", "acc-u").await;
    let second = crate::webauthn::RegOutcome {
        credential_id: "cred-second".into(),
        pub_x: "x".into(),
        pub_y: "y".into(),
        sign_count: 0,
        aaguid: String::new(),
    };
    crate::registration::save_credential(&*fs, "u@example.com", "acc-u", &second)
        .await
        .unwrap();
    check_page("account (signed out)", "パスキーでログイン", |h| {
        let p = p.clone();
        async move {
            body_of(
                account::account_page(
                    State(p),
                    h,
                    CookieJar::default(),
                    Query(account::AccountQuery::default()),
                )
                .await,
            )
            .await
        }
    })
    .await;
    let jar = login_as(&p, "acc-u").await;
    check_page(
        "account (signed in)",
        "この端末のパスキーを追加",
        |h| {
            let (p, jar) = (p.clone(), jar.clone());
            async move {
                body_of(
                    account::account_page(
                        State(p),
                        h,
                        jar,
                        Query(account::AccountQuery::default()),
                    )
                    .await,
                )
                .await
            }
        },
    )
    .await;
}

/// /account はログイン中だけログアウトを出し、登録日を持たない パスキーに 1970 年を出さない。
/// ログアウト後の「ログインへ」は demo RP（/）でなく /account を指す。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn the_account_page_signs_out_and_hides_unknown_dates() {
    let (p, fs) = with_firestore().await;
    register(&fs, "u@example.com", "acc-u").await;
    let legacy = crate::webauthn::RegOutcome {
        credential_id: "cred-legacy".into(),
        pub_x: "x".into(),
        pub_y: "y".into(),
        sign_count: 0,
        aaguid: String::new(),
    };
    crate::registration::save_credential(&*fs, "u@example.com", "acc-u", &legacy)
        .await
        .unwrap();
    let mut f = fs
        .get_doc("credentials", "cred-legacy")
        .await
        .unwrap()
        .unwrap();
    f.as_object_mut().unwrap().remove("createdAt");
    fs.set_doc("credentials", "cred-legacy", f).await.unwrap();

    let logout = format!(r#"action="{}""#, p.path("/end-session"));
    let out = body_of(
        account::account_page(
            State(p.clone()),
            accept(Some("ja")),
            CookieJar::default(),
            Query(account::AccountQuery::default()),
        )
        .await,
    )
    .await;
    assert!(!out.contains(&logout), "未ログインでログアウトを出した");

    let jar = login_as(&p, "acc-u").await;
    let html = body_of(
        account::account_page(
            State(p.clone()),
            accept(Some("ja")),
            jar,
            Query(account::AccountQuery::default()),
        )
        .await,
    )
    .await;
    assert!(html.contains(&logout), "ログアウトが無い");
    assert!(!html.contains(r#"data-ts="0""#), "登録日 0 を日付にした");

    // ログアウトは sid を消す。`__Host-` の cookie は、張ったときと同じ属性でないとブラウザが消さない。
    let mut h = HeaderMap::new();
    h.insert(axum::http::header::COOKIE, "__Host-sid=x".parse().unwrap());
    let q: oidc::EndSessionQuery = serde_urlencoded::from_str("").unwrap();
    let out = oidc::end_session(
        State(p.clone()),
        accept(None),
        CookieJar::from_headers(&h),
        Query(q),
    )
    .await;
    let set = out.headers()[axum::http::header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(set.starts_with("__Host-sid=;"), "{set}");
    super::assert_host_cookie(&set);
    let q: oidc::EndSessionQuery = serde_urlencoded::from_str("").unwrap();
    let done = body_of(
        oidc::end_session(
            State(p.clone()),
            accept(Some("ja")),
            CookieJar::default(),
            Query(q),
        )
        .await,
    )
    .await;
    assert!(
        done.contains(&format!(r#"href="{}""#, p.path("/account"))),
        "{done}"
    );
}

/// パソコンのログイン画面には QR コードでスマホのパスキーを使う案内を、メールのリンクで作り終えた
/// /account には元のパソコンでの続け方を添える（どちらも端末の種類で JS が出し分ける）。
#[cfg(feature = "gcp")]
#[tokio::test]
async fn sign_in_screens_explain_using_a_phone_passkey_by_qr_code() {
    let qr = "このパソコンにパスキーが無いときは、ログインを押すと出る QR コードを、パスキーのあるスマホで読み取ってください。";
    let phone = "パソコンで続けるときは、パソコンでログインを押すと出る QR コードを、このスマホで読み取ってください。";
    assert!(login_page(accept(Some("ja"))).await.contains(qr));

    let (p, fs) = with_firestore().await;
    register(&fs, "q@example.com", "acc-q").await;
    let out = body_of(
        account::account_page(
            State(p.clone()),
            accept(Some("ja")),
            CookieJar::default(),
            Query(account::AccountQuery::default()),
        )
        .await,
    )
    .await;
    assert!(out.contains(qr), "{out}");

    let jar = login_as(&p, "acc-q").await;
    let plain = body_of(
        account::account_page(
            State(p.clone()),
            accept(Some("ja")),
            jar.clone(),
            Query(account::AccountQuery::default()),
        )
        .await,
    )
    .await;
    assert!(
        !plain.contains(phone),
        "メールから来ていないのに続け方を出した"
    );
    let q: account::AccountQuery = serde_urlencoded::from_str("recovered=1").unwrap();
    let after =
        body_of(account::account_page(State(p.clone()), accept(Some("ja")), jar, Query(q)).await)
            .await;
    assert!(after.contains(phone), "{after}");
}
