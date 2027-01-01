//! 状態を変える操作（管理画面の POST と、利用者の passkey の追加・削除・復旧・登録し直し）は、監査の記録を 1 件ずつ残す。
//! 記録を書けなければ、その操作を断り、何も変えない。CLI の副命令は `gcp.rs` の試験で確かめる。

use super::*;
use crate::document_store::{DocumentStore, FailingDocs};

const CLIENT: &str = "audit-rp";

#[derive(Clone, Copy, Debug)]
enum Op {
    Disable,
    Enable,
    Delete,
    DeletePasskeys,
    GrantAdmin,
    RevokeAdmin,
    RevokeClient,
    SetPostLogout,
    SetInitiateLogin,
    ClearSecret,
    SetRequirePar,
    SetDpopBound,
    MintIat,
    RevokeIat,
    AddPasskey,
    DeletePasskey,
    RecoverPasskey,
    ReregisterPasskey,
    SignOutEverywhere,
    SignOutEverywhereByAdmin,
}

const OPS: [Op; 20] = [
    Op::Disable,
    Op::Enable,
    Op::Delete,
    Op::DeletePasskeys,
    Op::GrantAdmin,
    Op::RevokeAdmin,
    Op::RevokeClient,
    Op::SetPostLogout,
    Op::SetInitiateLogin,
    Op::ClearSecret,
    Op::SetRequirePar,
    Op::SetDpopBound,
    Op::MintIat,
    Op::RevokeIat,
    Op::AddPasskey,
    Op::DeletePasskey,
    Op::RecoverPasskey,
    Op::ReregisterPasskey,
    Op::SignOutEverywhere,
    Op::SignOutEverywhereByAdmin,
];

struct World {
    p: Arc<Provider>,
    docs: Arc<FailingDocs>,
    admin: String,
    user_email: String,
    user: String,
    /// 操作の前に張った利用者の session。失効させる操作が断られたら残っているはず。
    user_sid: String,
    iat_hash: String,
    recovery_token: String,
}

fn instance_on(docs: Arc<FailingDocs>) -> Arc<Provider> {
    let p = Provider::new("http://localhost:8099").with_document_store(docs.clone());
    #[cfg(any(feature = "gcp", feature = "sqlite"))]
    let p = p.with_store(Arc::new(crate::firestore_store::FirestoreStore::new(docs)));
    with_test_clients(p)
}

/// 管理者 1 人と、passkey を 2 本持つ利用者 1 人と、client 1 つと、未使用の IAT 1 つ。
/// 操作が断られずに通る形に、利用者を置く（戻す・削除は凍結済み、管理者を外すは管理者）。
async fn world(docs: FailingDocs, op: Op) -> World {
    let docs = Arc::new(docs);
    let p = instance_on(docs.clone());
    let fs: &dyn DocumentStore = &*docs;
    // 管理画面の門が見るのは session と admins だけなので、管理者は passkey を持たせない
    // （register_test_account は同じ credential id で作るので、2 人は作れない）。
    let admin = "acc-admin".to_string();
    crate::admin_store::grant_admin(fs, &admin, "test")
        .await
        .unwrap();
    let user_email = format!("user-{}@example.com", uuid::Uuid::new_v4());
    let (_, _, user) = register_test_account(&p, &user_email).await;
    add_passkey(&p, &user_email, &user, b"second").await;
    match op {
        Op::Enable | Op::Delete => crate::registration::set_disabled(fs, &user_email, true)
            .await
            .unwrap(),
        Op::RevokeAdmin => {
            crate::admin_store::grant_admin(fs, &user, "test")
                .await
                .unwrap();
        }
        // 管理者が passkey を全部消した後に、同じメールで登録し直す。
        Op::ReregisterPasskey => {
            crate::registration::remove_all_credentials(fs, &user_email)
                .await
                .unwrap();
        }
        _ => {}
    }
    let user_sid = session_jar(&p, &user, now())
        .await
        .get(SID_COOKIE)
        .unwrap()
        .value()
        .to_string();
    // 秘密を消す操作が通るのは、秘密で入らない client に秘密が残っているときだけ。
    let clear_secret = matches!(op, Op::ClearSecret);
    crate::dcr_store::save_client(
        fs,
        &Client {
            client_id: CLIENT.into(),
            redirect_uris: vec!["https://rp.example.com/cb".into()],
            post_logout_redirect_uris: vec![],
            initiate_login_uri: None,
            token_endpoint_auth_method: if clear_secret {
                "private_key_jwt".into()
            } else {
                "none".into()
            },
            client_secret: clear_secret.then(|| "hash".into()),
            grant_types: vec!["authorization_code".into()],
            dpop_bound: false,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: true,
            id_token_signed_response_alg: None,
            scope: None,
        },
    )
    .await
    .unwrap();
    let (_, iat_hash) = crate::dcr::gen_random_token();
    crate::dcr_store::put_iat(
        fs,
        &iat_hash,
        &crate::dcr::IatConstraints {
            allowed_redirect_hosts: vec!["rp.example.com".into()],
            allowed_grant_types: vec!["authorization_code".into()],
            profile: crate::dcr::ClientProfile::Public,
        },
        now() + 3600,
        false,
    )
    .await
    .unwrap();
    let recovery_token = crate::registration::create_recovery_challenge(fs, &user_email)
        .await
        .unwrap();
    World {
        p,
        docs,
        admin,
        user_email,
        user,
        user_sid,
        iat_hash,
        recovery_token,
    }
}

/// 操作が変えうる状態を並べたもの。断られた操作の前後で同じであることを見る。
async fn snapshot(w: &World) -> String {
    let fs: &dyn DocumentStore = &*w.docs;
    let account = crate::registration::get_account(fs, &w.user_email)
        .await
        .unwrap();
    let passkeys = match &account {
        Some(a) => crate::registration::list_credentials(fs, a)
            .await
            .unwrap()
            .len(),
        None => 0,
    };
    let client = crate::dcr_store::load_client(fs, CLIENT).await.map(|c| {
        (
            c.post_logout_redirect_uris,
            c.initiate_login_uri,
            c.client_secret.is_some(),
            c.require_par,
            c.dpop_bound,
        )
    });
    let mut iats: Vec<String> = crate::dcr_store::list_pending_iats(fs)
        .await
        .unwrap()
        .into_iter()
        .map(|i| i.hash)
        .collect();
    iats.sort();
    let session = w.p.store.get_session(&w.user_sid).await.unwrap().is_some();
    format!(
        "disabled={:?} passkeys={passkeys} session={session} admin={} client={client:?} iats={iats:?} recovery={:?}",
        account.map(|a| a.disabled),
        crate::admin_store::is_admin(fs, &w.user).await.unwrap(),
        crate::registration::peek_recovery(fs, &w.recovery_token)
            .await
            .unwrap()
            .is_some(),
    )
}

async fn admin_jar(w: &World) -> CookieJar {
    session_jar(&w.p, &w.admin, 0).await
}

fn form<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> Form<T> {
    Form(serde_json::from_value(v).unwrap())
}

/// 操作を 1 回して、その応答と、残るはずの記録の (actor, action, target) を返す。
/// mint の target は作った IAT のハッシュで、前もって分からないので None。
async fn run(w: &World, op: Op) -> (Response, (String, &'static str, Option<String>)) {
    let p = w.p.clone();
    let h = HeaderMap::new;
    let user = || Path(w.user.clone());
    let by_admin = |action| (w.admin.clone(), action, Some(w.user.clone()));
    let on_client = |action| (w.admin.clone(), action, Some(CLIENT.to_string()));
    let by_user = |action| (w.user.clone(), action, Some(w.user.clone()));
    match op {
        Op::Disable => (
            admin::user_disable(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("disable_account"),
        ),
        Op::Enable => (
            admin::user_enable(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("enable_account"),
        ),
        Op::Delete => (
            admin::user_delete(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("delete_account"),
        ),
        Op::DeletePasskeys => (
            admin::user_delete_passkeys(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("delete_passkeys"),
        ),
        Op::SignOutEverywhereByAdmin => (
            admin::user_sign_out_everywhere(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("sign_out_everywhere"),
        ),
        Op::SignOutEverywhere => {
            let jar = session_jar(&w.p, &w.user, now()).await;
            (
                account::sign_out_everywhere(State(p), h(), jar).await,
                by_user("sign_out_everywhere"),
            )
        }
        Op::GrantAdmin => (
            admin::user_grant_admin(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("grant_admin"),
        ),
        Op::RevokeAdmin => (
            admin::user_revoke_admin(State(p), h(), admin_jar(w).await, user()).await,
            by_admin("revoke_admin"),
        ),
        Op::RevokeClient => (
            admin::client_revoke(State(p), h(), admin_jar(w).await, Path(CLIENT.into())).await,
            on_client("revoke_client"),
        ),
        Op::SetPostLogout => (
            admin::client_set_post_logout(
                State(p),
                h(),
                admin_jar(w).await,
                Path(CLIENT.into()),
                form(json!({ "post_logout_redirect_uris": "https://rp.example.com/bye" })),
            )
            .await,
            on_client("set_post_logout_redirect_uris"),
        ),
        Op::SetInitiateLogin => (
            admin::client_set_initiate_login(
                State(p),
                h(),
                admin_jar(w).await,
                Path(CLIENT.into()),
                form(json!({ "initiate_login_uri": "https://rp.example.com/login" })),
            )
            .await,
            on_client("set_initiate_login_uri"),
        ),
        Op::ClearSecret => (
            admin::client_clear_secret(State(p), h(), admin_jar(w).await, Path(CLIENT.into()))
                .await,
            on_client("clear_client_secret"),
        ),
        Op::SetRequirePar => (
            admin::client_set_require_par(
                State(p),
                h(),
                admin_jar(w).await,
                Path(CLIENT.into()),
                form(json!({ "require_par": "true" })),
            )
            .await,
            on_client("set_require_par"),
        ),
        Op::SetDpopBound => (
            admin::client_set_dpop_bound(
                State(p),
                h(),
                admin_jar(w).await,
                Path(CLIENT.into()),
                form(json!({ "dpop_bound": "true" })),
            )
            .await,
            on_client("set_dpop_bound"),
        ),
        Op::MintIat => (
            admin::iat_mint_submit(
                State(p),
                h(),
                admin_jar(w).await,
                form(json!({
                    "profile": "public",
                    "redirect_hosts": "rp.example.com",
                    "grant_types": "",
                    "ttl_hours": 1,
                })),
            )
            .await,
            (w.admin.clone(), "mint_iat", None),
        ),
        Op::RevokeIat => {
            let update_time = crate::dcr_store::list_pending_iats(&*w.docs)
                .await
                .unwrap()
                .into_iter()
                .find(|i| i.hash == w.iat_hash)
                .unwrap()
                .update_time;
            (
                admin::iat_revoke(
                    State(p),
                    h(),
                    admin_jar(w).await,
                    Path(w.iat_hash.clone()),
                    form(json!({ "update_time": update_time })),
                )
                .await,
                (w.admin.clone(), "revoke_iat", Some(w.iat_hash.clone())),
            )
        }
        Op::AddPasskey => {
            let jar = session_jar(&w.p, &w.user, now()).await;
            let r = match account_add(&w.p, &jar, b"third").await {
                Ok(_) => StatusCode::CREATED.into_response(),
                Err(r) => r,
            };
            (r, by_user("add_passkey"))
        }
        Op::DeletePasskey => {
            let jar = session_jar(&w.p, &w.user, now()).await;
            (
                delete_via_account(&w.p, &jar, b"second").await,
                by_user("delete_passkey"),
            )
        }
        Op::RecoverPasskey => {
            let r = match recover_add(&w.p, &w.recovery_token, CookieJar::default(), b"third").await
            {
                Ok((_, r)) => r,
                Err(r) => r,
            };
            (r, by_user("recover_passkey"))
        }
        Op::ReregisterPasskey => {
            let fs: &dyn DocumentStore = &*w.docs;
            let token = crate::registration::create_email_challenge(fs, &w.user_email)
                .await
                .unwrap();
            let opts_req: register::RegPkOptionsReq =
                serde_json::from_value(json!({ "token": token })).unwrap();
            let opts = register::register_passkey_options(State(p.clone()), Json(opts_req)).await;
            assert_eq!(opts.status(), StatusCode::OK, "登録し直しの options");
            let challenge = body_json(opts).await["challenge"]
                .as_str()
                .unwrap()
                .to_string();
            let key = SigningKey::generate();
            let (att, cdj) =
                make_reg_ceremony(&key, b"reregistered", &challenge, &p.origin(), &p.rp_id());
            let req: register::RegVerifyReq = serde_json::from_value(json!({
                "token": token,
                "response": { "clientDataJSON": cdj, "attestationObject": att },
            }))
            .unwrap();
            (
                register::register_passkey_verify(State(p), CookieJar::default(), Json(req)).await,
                by_user("reregister_passkey"),
            )
        }
    }
}

/// 操作ごとに、だれが・何を・どれにしたかの記録が 1 件増え、結果は done になる。
#[tokio::test]
async fn every_change_leaves_one_audit_record_with_who_what_and_which() {
    for op in OPS {
        let w = world(FailingDocs::up(), op).await;
        let before = w.docs.list_collection("auditLog").await.unwrap();
        assert!(before.is_empty(), "{op:?}: 準備で記録が残った");
        let (resp, (actor, action, target)) = run(&w, op).await;
        let status = resp.status();
        assert!(
            status.is_success() || status.is_redirection(),
            "{op:?}: 操作が通らない {status}"
        );
        let after = w.docs.list_collection("auditLog").await.unwrap();
        assert_eq!(after.len(), 1, "{op:?}: 記録が 1 件でない");
        let fields = &after[0].1;
        let field = |k| {
            crate::firestore::field_str(fields, k)
                .unwrap_or("")
                .to_string()
        };
        assert_eq!(field("actor"), actor, "{op:?}: だれが");
        assert_eq!(field("action"), action, "{op:?}: 何を");
        let target = match target {
            Some(t) => t,
            None => crate::dcr_store::list_pending_iats(&*w.docs)
                .await
                .unwrap()
                .into_iter()
                .map(|i| i.hash)
                .find(|h| *h != w.iat_hash)
                .expect("作った IAT"),
        };
        assert_eq!(field("target"), target, "{op:?}: どれに");
        assert_eq!(field("result"), "done", "{op:?}: 結果");
    }
}

/// 記録を書けない保存先では、どの操作も 503 で断り、状態を変えない。
#[tokio::test]
async fn a_change_is_refused_and_nothing_changes_when_the_audit_record_cannot_be_written() {
    for op in OPS {
        let w = world(FailingDocs::only("auditLog"), op).await;
        let before = snapshot(&w).await;
        let (resp, _) = run(&w, op).await;
        assert_eq!(
            resp.status(),
            StatusCode::SERVICE_UNAVAILABLE,
            "{op:?}: 記録を書けないのに断らない"
        );
        assert_eq!(snapshot(&w).await, before, "{op:?}: 状態が変わった");
    }
}
