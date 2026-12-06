//! 登録と復旧のメール: 頼まれたアドレスが登録済みかで送るメールを分け、画面の応答は分けない。
//! passkey を足したら（復旧・アカウントの画面・登録し直し）、持ち主に知らせる。新規登録では知らせない。

use super::*;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Verification,
    AlreadyRegistered,
    Recovery,
    PasskeyAdded,
}

/// 送ったメールを (種類, 宛先, リンク) で残す Mailer。
#[derive(Default)]
struct Recorder(Mutex<Vec<(Kind, String, String)>>);

impl Recorder {
    fn push(&self, kind: Kind, to: &str, url: &str) {
        self.0
            .lock()
            .unwrap()
            .push((kind, to.to_string(), url.to_string()));
    }
    fn to(&self, email: &str) -> Vec<(Kind, String)> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, to, _)| to == email)
            .map(|(k, _, url)| (k.clone(), url.clone()))
            .collect()
    }
}

#[async_trait::async_trait]
impl crate::mailer::Mailer for Recorder {
    async fn send_verification(&self, to: &str, url: &str, _: Option<Lang>) -> Result<(), String> {
        self.push(Kind::Verification, to, url);
        Ok(())
    }
    async fn send_already_registered(&self, to: &str, _: Option<Lang>) -> Result<(), String> {
        self.push(Kind::AlreadyRegistered, to, "");
        Ok(())
    }
    async fn send_recovery(&self, to: &str, url: &str, _: Option<Lang>) -> Result<(), String> {
        self.push(Kind::Recovery, to, url);
        Ok(())
    }
    async fn send_passkey_added(&self, to: &str, _: Option<Lang>) -> Result<(), String> {
        self.push(Kind::PasskeyAdded, to, "");
        Ok(())
    }
}

async fn provider_with_recorder() -> (Arc<Provider>, Arc<Recorder>) {
    let rec = Arc::new(Recorder::default());
    let p = Arc::try_unwrap(test_provider().await)
        .ok()
        .expect("test_provider の Provider がほかでも持たれている");
    (Arc::new(p.with_mailer(rec.clone())), rec)
}

fn from_ip(n: usize) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(
        "x-forwarded-for",
        format!("192.0.2.{}", 20 + n).parse().unwrap(),
    );
    h
}

#[derive(Clone, Copy, Debug)]
enum Entry {
    SignupForm,
    RecoverForm,
    NativeApi,
}

/// 入口からメールを頼み、(状態, 画面の本文) を返す。
async fn request_mail(
    p: &Arc<Provider>,
    entry: Entry,
    email: &str,
    n: usize,
) -> (StatusCode, String) {
    let r = match entry {
        Entry::SignupForm => {
            let form: register::RegisterForm =
                serde_json::from_value(json!({ "email": email })).unwrap();
            register::register_submit(
                State(p.clone()),
                from_ip(n),
                CookieJar::default(),
                Form(form),
            )
            .await
        }
        Entry::RecoverForm => {
            let form: recover::RecoverForm =
                serde_json::from_value(json!({ "email": email })).unwrap();
            recover::recover_submit(
                State(p.clone()),
                from_ip(n),
                CookieJar::default(),
                Form(form),
            )
            .await
        }
        Entry::NativeApi => {
            let req: register::EmailChallengeReq =
                serde_json::from_value(json!({ "email": email })).unwrap();
            register::register_email_challenge(State(p.clone()), from_ip(n), Json(req)).await
        }
    };
    (r.status(), body_text(r).await)
}

#[tokio::test]
async fn a_registered_address_gets_a_recovery_link_and_others_a_signup_link_with_the_same_response()
{
    let (p, rec) = provider_with_recorder().await;
    let fs = p.docs.as_deref().unwrap();
    let mut n = 0;
    for entry in [Entry::SignupForm, Entry::RecoverForm, Entry::NativeApi] {
        let registered = format!("registered-{}@example.com", uuid::Uuid::new_v4());
        let id = uuid::Uuid::new_v4().to_string();
        add_passkey(&p, &registered, &id, id.as_bytes()).await;
        let admin = format!("admin-{}@example.com", uuid::Uuid::new_v4());
        let admin_id = uuid::Uuid::new_v4().to_string();
        add_passkey(&p, &admin, &admin_id, admin_id.as_bytes()).await;
        crate::admin_store::grant_admin(fs, &admin_id, "test")
            .await
            .unwrap();
        let frozen = format!("frozen-{}@example.com", uuid::Uuid::new_v4());
        let frozen_id = uuid::Uuid::new_v4().to_string();
        add_passkey(&p, &frozen, &frozen_id, frozen_id.as_bytes()).await;
        crate::account_admin::disable_account(fs, &*p.store, "test", &frozen)
            .await
            .unwrap();
        let newcomer = format!("newcomer-{}@example.com", uuid::Uuid::new_v4());

        let mut responses = vec![];
        for who in [&registered, &admin, &frozen, &newcomer] {
            n += 1;
            responses.push(request_mail(&p, entry, who, n).await);
        }

        let got = rec.to(&registered);
        assert_eq!(got.len(), 1, "{entry:?}: {got:?}");
        assert_eq!(
            got[0].0,
            Kind::Recovery,
            "{entry:?}: 登録済みに復旧のリンクが行かない"
        );
        assert!(got[0].1.contains("/recover?t="), "{entry:?}: {}", got[0].1);

        // 管理者と凍結したアカウントには復旧を出さないので、リンクの無い案内だけを送る。
        for refused in [&admin, &frozen] {
            assert_eq!(
                rec.to(refused),
                vec![(Kind::AlreadyRegistered, String::new())],
                "{entry:?}: {refused}"
            );
        }

        let got = rec.to(&newcomer);
        assert_eq!(got.len(), 1, "{entry:?}: {got:?}");
        assert_eq!(
            got[0].0,
            Kind::Verification,
            "{entry:?}: 未登録に登録のリンクが行かない"
        );
        assert!(
            got[0].1.contains("t=") && !got[0].1.contains("/recover"),
            "{entry:?}: {}",
            got[0].1
        );

        assert!(responses[0].0.is_success(), "{entry:?}: {:?}", responses[0]);
        assert!(
            responses.iter().all(|r| *r == responses[0]),
            "{entry:?}: 登録の有無で応答が変わる: {responses:?}"
        );
    }
}

/// 知らせは応答の後に別の task で送るので、届くまで（届かなければ 2 秒）待ってから、その宛先へのメールを返す。
async fn mails_to(rec: &Recorder, email: &str) -> Vec<(Kind, String)> {
    for _ in 0..200 {
        if !rec.to(email).is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    rec.to(email)
}

fn told() -> Vec<(Kind, String)> {
    vec![(Kind::PasskeyAdded, String::new())]
}

#[tokio::test]
async fn a_new_sign_up_does_not_send_the_passkey_notice() {
    let (p, rec) = provider_with_recorder().await;
    let email = format!("probe-{}@example.com", uuid::Uuid::new_v4());
    register_test_account(&p, &email).await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert_eq!(
        rec.to(&email),
        vec![],
        "新規登録で passkey の追加を知らせた"
    );
}

#[tokio::test]
async fn adding_a_passkey_from_the_account_page_tells_the_owner() {
    let (p, rec) = provider_with_recorder().await;
    let email = format!("probe-{}@example.com", uuid::Uuid::new_v4());
    let (_, _, account_id) = register_test_account(&p, &email).await;
    let jar = session_jar(&p, &account_id, now()).await;
    account_add(&p, &jar, b"added-from-account")
        .await
        .unwrap_or_else(|r| panic!("足せない: {}", r.status()));
    assert_eq!(
        mails_to(&rec, &email).await,
        told(),
        "アカウントの画面で passkey を足したのに持ち主に知らせない"
    );
}

#[tokio::test]
async fn re_registering_an_existing_account_tells_the_owner() {
    let (p, rec) = provider_with_recorder().await;
    let fs = p.docs.as_deref().unwrap();
    let email = format!("probe-{}@example.com", uuid::Uuid::new_v4());
    let (_, _, first) = register_test_account(&p, &email).await;
    // 管理者が passkey を全部消した後に、同じメールで登録し直す。
    crate::registration::remove_all_credentials(fs, &email)
        .await
        .unwrap();
    let (_, _, again) = register_test_account(&p, &email).await;
    assert_eq!(first, again, "既にあるアカウントに足していない");
    assert_eq!(
        mails_to(&rec, &email).await,
        told(),
        "登録し直しで passkey を足したのに持ち主に知らせない"
    );
}

#[tokio::test]
async fn adding_a_passkey_by_recovery_tells_the_owner() {
    let (p, rec) = provider_with_recorder().await;
    let fs = p.docs.as_deref().unwrap();
    let email = format!("probe-{}@example.com", uuid::Uuid::new_v4());
    register_test_account(&p, &email).await;
    let token = crate::registration::create_recovery_challenge(fs, &email)
        .await
        .unwrap();
    recover_add(&p, &token, CookieJar::default(), b"recovered-and-told")
        .await
        .unwrap();
    assert_eq!(
        mails_to(&rec, &email).await,
        told(),
        "復旧で passkey を足したのに持ち主に知らせない"
    );
}
