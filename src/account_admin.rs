//! アカウント無効化（disabled フラグ）とセッション/トークン失効の安全網。
//!
//! 管理者がアカウントを凍結する際、以後の新規ログイン/CIBA承認を拒否しつつ（[`crate::registration::set_disabled`]
//! と login.rs/ciba.rs 側のチェック）、既存の SSO セッション・access token・refresh token も
//! 同時に破棄する。refresh token は TTL が14日と長くローテーションもするため、これを
//! revoke しないと「凍結したのに攻撃者が最大14日間 refresh でアクセスし続けられる」という
//! 抜け穴になる（過去の実装ミス: ACCESS_TTL(15分)と混同してrefresh tokenを対象外にしていた）。
//!
//! これらは account_id → doc の逆引きインデックスを別途維持せず、既存の
//! [`crate::firestore::Firestore::query_eq`]（ciba.rs の list_pending/list_history と同じ
//! 仕組み）でその場検索する。

use crate::audit_log::Outcome;
use crate::document_store::DocumentStore;
#[cfg(all(test, feature = "gcp"))]
use crate::firestore::Firestore;
use crate::store::Store;
use crate::{audit_log, registration};

pub use crate::store::RevocationCounts;

#[derive(Debug)]
pub enum OpError {
    Store(String),
    /// 凍結は済んだ（新しいログインは止まる）が、失効しきれなかった session・token がある。
    RevocationIncomplete(RevocationCounts),
    /// 監査の記録を書けなかったので、何も変えずに断った。
    AuditUnavailable(String),
}

impl From<String> for OpError {
    fn from(e: String) -> Self {
        OpError::Store(e)
    }
}

impl std::fmt::Display for OpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpError::Store(e) => f.write_str(e),
            OpError::RevocationIncomplete(c) => f.write_str(&incomplete(c)),
            OpError::AuditUnavailable(e) => write!(f, "audit log unavailable: {e}"),
        }
    }
}

async fn begin(
    fs: &dyn DocumentStore,
    actor: &str,
    action: &str,
    target: &str,
    detail: &str,
) -> Result<audit_log::Started, OpError> {
    audit_log::begin(fs, actor, action, target, detail)
        .await
        .map_err(OpError::AuditUnavailable)
}

fn counts_detail(c: &RevocationCounts) -> String {
    format!(
        "sessions={} access_tokens={} refresh_tokens={} query_errors={:?} delete_errors={}",
        c.sessions, c.access_tokens, c.refresh_tokens, c.query_errors, c.delete_errors
    )
}

#[derive(Debug, PartialEq, Eq)]
pub enum DisableOutcome {
    Disabled(RevocationCounts),
    /// 既に disabled=true だった場合。再実行は安全（べき等）で、セッション/トークン失効も
    /// 取りこぼしがないよう毎回試みる（前回の失効が部分的に失敗していた場合の再試行を兼ねる）。
    AlreadyDisabled(RevocationCounts),
    NotFound,
}

#[derive(Debug, PartialEq, Eq)]
pub enum EnableOutcome {
    Enabled,
    AlreadyEnabled,
    NotFound,
}

/// actor は監査ログへ記録する呼び出し主体（CLI実行なら"cli"）。
pub async fn disable_account(
    fs: &dyn DocumentStore,
    store: &dyn Store,
    actor: &str,
    email: &str,
) -> Result<DisableOutcome, OpError> {
    let cred = match registration::get_account(fs, email).await? {
        Some(a) => a,
        None => return Ok(DisableOutcome::NotFound),
    };
    let already_disabled = cred.disabled;
    let rec = begin(
        fs,
        actor,
        "disable_account",
        &cred.account_id,
        &format!("email={email}"),
    )
    .await?;
    // 既に凍結済みでも書く。読んでから書くまでに戻されていても、記録（done）とアカウントの状態がずれない。
    // 凍結は失効をやり直すので、既に凍結済みでも done にする（unchanged にはしない）。
    if let Err(e) = registration::set_disabled(fs, email, true).await {
        audit_log::finish(fs, rec, Outcome::Failed, &format!("disabled=false {e}")).await;
        return Err(e.into());
    }
    let counts = store.revoke_account(&cred.account_id, "").await;
    let result = if counts.complete() {
        Outcome::Done
    } else {
        Outcome::Failed
    };
    audit_log::finish(
        fs,
        rec,
        result,
        &format!(
            "already_disabled={already_disabled} {}",
            counts_detail(&counts)
        ),
    )
    .await;
    // 凍結は済んでいる（新しいログインは止まる）が、残った session・token があるかもしれない。
    // 完了とは返さない。もう一度の実行（AlreadyDisabled）で失効し直す。
    if !counts.complete() {
        return Err(OpError::RevocationIncomplete(counts));
    }
    Ok(if already_disabled {
        DisableOutcome::AlreadyDisabled(counts)
    } else {
        DisableOutcome::Disabled(counts)
    })
}

/// AlreadyEnabled(no-op)でも disable_account 同様に必ず監査ログを残す
/// （「べき等な管理操作の再実行」を disable/enable で対称に扱う）。
pub async fn enable_account(
    fs: &dyn DocumentStore,
    actor: &str,
    email: &str,
) -> Result<EnableOutcome, OpError> {
    let cred = match registration::get_account(fs, email).await? {
        Some(a) => a,
        None => return Ok(EnableOutcome::NotFound),
    };
    let rec = begin(
        fs,
        actor,
        "enable_account",
        &cred.account_id,
        &format!("email={email}"),
    )
    .await?;
    if !cred.disabled {
        audit_log::finish(fs, rec, Outcome::Unchanged, "already_enabled=true").await;
        return Ok(EnableOutcome::AlreadyEnabled);
    }
    if let Err(e) = registration::set_disabled(fs, email, false).await {
        audit_log::finish(fs, rec, Outcome::Failed, &e).await;
        return Err(e.into());
    }
    audit_log::finish(fs, rec, Outcome::Done, "").await;
    Ok(EnableOutcome::Enabled)
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeleteOutcome {
    Deleted(RevocationCounts),
    /// 凍結していないアカウントは消さない（削除は凍結の後に人が選ぶ、二段の操作に限る）。
    NotDisabled,
    NotFound,
}

/// 凍結済みのアカウントを完全に消す。accounts・credentials・accountsByUuid・profiles と、
/// セッション・トークンを消し、監査ログを残す。
pub async fn delete_account(
    fs: &dyn DocumentStore,
    store: &dyn Store,
    actor: &str,
    email: &str,
) -> Result<DeleteOutcome, OpError> {
    let cred = match registration::get_account(fs, email).await? {
        Some(a) => a,
        None => return Ok(DeleteOutcome::NotFound),
    };
    if !cred.disabled {
        return Ok(DeleteOutcome::NotDisabled);
    }
    let rec = begin(
        fs,
        actor,
        "delete_account",
        &cred.account_id,
        &format!("email={email}"),
    )
    .await?;
    let counts = store.revoke_account(&cred.account_id, "").await;
    let detail = counts_detail(&counts);
    // 失効しきれないまま消すと、残った session・token の持ち主を探す手掛かり（アカウント）が無くなる。
    // 凍結したまま残し、もう一度の削除で失効し直す。
    if !counts.complete() {
        audit_log::finish(fs, rec, Outcome::Failed, &format!("{detail} deleted=false")).await;
        return Err(OpError::RevocationIncomplete(counts));
    }
    let deleted = async {
        registration::delete_all_credentials(fs, &cred).await?;
        crate::fcm::delete_account_devices(fs, &cred.account_id).await?;
        fs.delete_doc("profiles", &cred.account_id).await?;
        fs.delete_doc("accountsByUuid", &cred.account_id).await?;
        fs.delete_doc("accounts", email).await
    }
    .await;
    if let Err(e) = deleted {
        audit_log::finish(
            fs,
            rec,
            Outcome::Failed,
            &format!("{detail} deleted=partly {e}"),
        )
        .await;
        return Err(e.into());
    }
    audit_log::finish(fs, rec, Outcome::Done, &detail).await;
    Ok(DeleteOutcome::Deleted(counts))
}

/// passkey だけを全部消す。アカウント（accountId＝sub）とプロフィールは残すので、登録し直しても
/// 同じ人のまま。端末をなくしたときなどに使うので、セッションとトークンも失効させる。
/// アカウントが無ければ None。
pub async fn delete_passkeys(
    fs: &dyn DocumentStore,
    store: &dyn Store,
    actor: &str,
    email: &str,
) -> Result<Option<usize>, OpError> {
    let Some(a) = registration::get_account(fs, email).await? else {
        return Ok(None);
    };
    if a.account_id.is_empty() {
        return Err(format!("{email}: accountId missing").into());
    }
    let rec = begin(
        fs,
        actor,
        "delete_passkeys",
        &a.account_id,
        &format!("email={email}"),
    )
    .await?;
    // 先に失効させる（passkey を消す途中で失敗しても、なくした端末のセッションは残さない）。
    let counts = store.revoke_account(&a.account_id, "").await;
    let removed = registration::remove_all_credentials(fs, email).await;
    // 1 回目の失効から消すまでの間に、消す passkey でログインした session を閉じる。
    let after = store.revoke_account(&a.account_id, "").await;
    let result = if !(removed.is_ok() && counts.complete() && after.complete()) {
        Outcome::Failed
    } else if matches!(removed, Ok(None)) {
        // 消す途中でアカウントが消えていた。
        Outcome::Unchanged
    } else {
        Outcome::Done
    };
    audit_log::finish(
        fs,
        rec,
        result,
        &format!(
            "passkeys={} {} after_removal: {}",
            match &removed {
                Ok(Some(n)) => format!("{n}"),
                Ok(None) => "not_found".to_string(),
                Err(e) => format!("failed({e})"),
            },
            counts_detail(&counts),
            counts_detail(&after)
        ),
    )
    .await;
    if !counts.complete() {
        return Err(OpError::RevocationIncomplete(counts));
    }
    if !after.complete() {
        return Err(OpError::RevocationIncomplete(after));
    }
    Ok(removed?)
}

/// その人の session・access token・refresh token を全部失効させる（全部の端末からログアウト）。
/// 凍結はしないので、passkey でログインし直せる。端末をなくしたときに、本人か管理者が使う。
/// 先にアカウントへ時刻（signedOutBefore）を書き、それより前のサインインから出たコード・RT・CIBA の承認では
/// 以後 token を出さない。
/// アカウントが無ければ None。
///
/// `current_sid` は本人が押した端末の session（管理者が使うときは空）。ほかを消しきってから最後に消す。
/// 先に消して、ほかを消し損ねると、本人はログインしていない扱いになり、同じ画面から消し直せない。
pub async fn sign_out_everywhere(
    fs: &dyn DocumentStore,
    store: &dyn Store,
    actor: &str,
    email: &str,
    current_sid: &str,
) -> Result<Option<RevocationCounts>, OpError> {
    let Some(a) = registration::get_account(fs, email).await? else {
        return Ok(None);
    };
    if a.account_id.is_empty() {
        return Err(format!("{email}: accountId missing").into());
    }
    let rec = begin(
        fs,
        actor,
        "sign_out_everywhere",
        &a.account_id,
        &format!("email={email}"),
    )
    .await?;
    // 消す前に時刻を書く。消している間に回された RT・出たコード・承認された CIBA も、発行の時に断られる（grants.rs）。
    if let Err(e) = registration::mark_signed_out(fs, email).await {
        audit_log::finish(
            fs,
            rec,
            Outcome::Failed,
            &format!("signed_out_before not written {e}"),
        )
        .await;
        return Err(e.into());
    }
    let mut counts = store.revoke_account(&a.account_id, current_sid).await;
    if counts.complete() && !current_sid.is_empty() {
        match store.delete_session(current_sid).await {
            Ok(()) => counts.sessions += 1,
            Err(e) => {
                tracing::error!("sign_out_everywhere: current session not deleted: {e}");
                counts.delete_errors += 1;
            }
        }
    }
    let result = if counts.complete() {
        Outcome::Done
    } else {
        Outcome::Failed
    };
    audit_log::finish(fs, rec, result, &counts_detail(&counts)).await;
    if !counts.complete() {
        return Err(OpError::RevocationIncomplete(counts));
    }
    Ok(Some(counts))
}

fn incomplete(c: &RevocationCounts) -> String {
    format!(
        "revocation incomplete: query_errors={:?} delete_errors={}",
        c.query_errors, c.delete_errors
    )
}

#[cfg(all(test, feature = "gcp"))]
mod tests {
    use super::*;
    use crate::firestore::fake_firestore;
    use crate::model::{AccessToken, RefreshToken, Session};
    use crate::store::Store;

    /// (emulator host, Firestore) を返す。host は同じ fake サーバを指す2つ目の Firestore
    /// （FirestoreStore 経由のセッション/トークン操作用）を作るために呼び出し側で使う。
    fn fstore(host: &str) -> crate::firestore_store::FirestoreStore {
        crate::firestore_store::FirestoreStore::new(std::sync::Arc::new(Firestore::new_for_test(
            "proj", host,
        )))
    }

    async fn setup() -> (String, Firestore) {
        let (host, _state) = fake_firestore::spawn().await;
        (host.clone(), Firestore::new_for_test("proj", host.clone()))
    }

    async fn register(fs: &dyn DocumentStore, email: &str, account_id: &str) {
        let outcome = crate::webauthn::RegOutcome {
            credential_id: format!("cred-{}", uuid::Uuid::new_v4().simple()),
            pub_x: "x".into(),
            pub_y: "y".into(),
            sign_count: 0,
            aaguid: String::new(),
        };
        registration::save_credential(fs, email, account_id, &outcome)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn disable_unknown_account_returns_not_found() {
        let (host, fs) = setup().await;
        let out = disable_account(&fs, &fstore(&host), "cli", "nobody@example.com")
            .await
            .unwrap();
        assert_eq!(out, DisableOutcome::NotFound);
    }

    #[tokio::test]
    async fn disable_revokes_sessions_access_and_refresh_tokens_but_not_other_accounts() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;
        register(&fs, "other@example.com", "acc-other").await;

        let store = crate::firestore_store::FirestoreStore::new(std::sync::Arc::new(
            Firestore::new_for_test("proj", host.clone()),
        ));
        store
            .save_session(Session {
                sid: "sid-1".into(),
                account_id: "acc-victim".into(),
                auth_time: 0,
            })
            .await
            .unwrap();
        store
            .save_session(Session {
                sid: "sid-other".into(),
                account_id: "acc-other".into(),
                auth_time: 0,
            })
            .await
            .unwrap();
        store
            .save_access_token(AccessToken {
                token: "at-victim".into(),
                client_id: "c".into(),
                account_id: "acc-victim".into(),
                scope: "openid".into(),
                jkt: None,
                aud: None,
                acr: None,
                auth_time: None,
                authorization_details: None,
                mandate_consumed: false,
            })
            .await
            .unwrap();
        store
            .save_refresh_token(RefreshToken {
                token: "rt-victim".into(),
                client_id: "c".into(),
                account_id: "acc-victim".into(),
                scope: "openid".into(),
                resource: None,
                jkt: None,
                acr: None,
                auth_time: None,
                family_id: "fam-1".into(),
                used: false,
                replaced_by: None,
            })
            .await
            .unwrap();

        let out = disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();
        assert_eq!(
            out,
            DisableOutcome::Disabled(RevocationCounts {
                sessions: 1,
                access_tokens: 1,
                refresh_tokens: 1,
                query_errors: vec![],
                delete_errors: 0,
            })
        );

        let cred = registration::get_account(&fs, "victim@example.com")
            .await
            .unwrap()
            .unwrap();
        assert!(cred.disabled);
        assert!(store.get_session("sid-1").await.unwrap().is_none());
        assert!(store.get_access_token("at-victim").await.unwrap().is_none());
        assert!(
            store
                .get_refresh_token("rt-victim")
                .await
                .unwrap()
                .is_none()
        );
        // 無関係のアカウントのセッションは残る。
        assert!(store.get_session("sid-other").await.unwrap().is_some());
    }

    #[tokio::test]
    async fn disable_is_idempotent_and_reports_already_disabled() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;
        disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();

        let out = disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();
        assert_eq!(
            out,
            DisableOutcome::AlreadyDisabled(RevocationCounts::default())
        );
    }

    #[tokio::test]
    async fn reregistration_preserves_disabled_flag() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;
        disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();

        // 機種変更等で passkey を作り直しても凍結は解除されない。
        register(&fs, "victim@example.com", "acc-victim").await;
        let cred = registration::get_account(&fs, "victim@example.com")
            .await
            .unwrap()
            .unwrap();
        assert!(cred.disabled, "再登録で凍結が解除されてはならない");
    }

    #[tokio::test]
    async fn enable_clears_flag_and_records_audit_even_when_noop() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;

        assert_eq!(
            enable_account(&fs, "cli", "victim@example.com")
                .await
                .unwrap(),
            EnableOutcome::AlreadyEnabled
        );

        disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();
        assert_eq!(
            enable_account(&fs, "cli", "victim@example.com")
                .await
                .unwrap(),
            EnableOutcome::Enabled
        );
        let cred = registration::get_account(&fs, "victim@example.com")
            .await
            .unwrap()
            .unwrap();
        assert!(!cred.disabled);

        // AlreadyEnabled の no-op でも監査ログは記録される(disable側との対称性)。
        let entries = fs
            .query_eq("auditLog", "action", "enable_account")
            .await
            .unwrap();
        assert_eq!(entries.len(), 2, "Enabled 1件 + AlreadyEnabled(no-op) 1件");
    }

    #[tokio::test]
    async fn delete_refuses_an_account_that_is_not_disabled() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;
        let out = delete_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();
        assert_eq!(out, DeleteOutcome::NotDisabled);
        assert!(
            registration::get_account(&fs, "victim@example.com")
                .await
                .unwrap()
                .is_some()
        );
    }

    #[tokio::test]
    async fn delete_unknown_account_returns_not_found() {
        let (host, fs) = setup().await;
        let out = delete_account(&fs, &fstore(&host), "cli", "nobody@example.com")
            .await
            .unwrap();
        assert_eq!(out, DeleteOutcome::NotFound);
    }

    #[tokio::test]
    async fn delete_removes_account_index_and_profile_but_not_other_accounts() {
        let (host, fs) = setup().await;
        register(&fs, "victim@example.com", "acc-victim").await;
        register(&fs, "other@example.com", "acc-other").await;
        let name = std::collections::HashMap::from([("name".to_string(), "被害者".to_string())]);
        registration::save_profile(&fs, "acc-victim", &name)
            .await
            .unwrap();
        registration::save_profile(&fs, "acc-other", &name)
            .await
            .unwrap();
        for id in ["acc-victim", "acc-other"] {
            fs.set_doc(
                "fcmTokens",
                id,
                serde_json::json!({ "token": crate::firestore::s("t") }),
            )
            .await
            .unwrap();
        }
        disable_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();

        let out = delete_account(&fs, &fstore(&host), "cli", "victim@example.com")
            .await
            .unwrap();
        assert_eq!(out, DeleteOutcome::Deleted(RevocationCounts::default()));

        assert!(
            fs.get_doc("accounts", "victim@example.com")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            fs.get_doc("accountsByUuid", "acc-victim")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            fs.get_doc("profiles", "acc-victim")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            fs.get_doc("fcmTokens", "acc-victim")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            fs.get_doc("fcmTokens", "acc-other")
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            fs.get_doc("accounts", "other@example.com")
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            fs.get_doc("accountsByUuid", "acc-other")
                .await
                .unwrap()
                .is_some()
        );
        assert!(fs.get_doc("profiles", "acc-other").await.unwrap().is_some());
        let entries = fs
            .query_eq("auditLog", "action", "delete_account")
            .await
            .unwrap();
        assert_eq!(entries.len(), 1);
    }

    /// 見つけた session を消せなかったら、凍結・削除・passkey の削除のどれも完了と返さず、監査ログに
    /// 消せなかった件数を残す。削除はアカウントを消さずに止まる。やり直せば消える。
    #[tokio::test]
    async fn a_session_that_could_not_be_revoked_fails_the_operation() {
        let (host, fake) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host.clone());
        register(&fs, "v@example.com", "acc-v").await;
        let store = fstore(&host);
        store
            .save_session(Session {
                sid: "S-V".into(),
                account_id: "acc-v".into(),
                auth_time: 0,
            })
            .await
            .unwrap();

        fake.fail_once("DELETE", "sessions", Some("S-V"));
        let e = disable_account(&fs, &store, "cli", "v@example.com")
            .await
            .unwrap_err();
        assert!(
            matches!(&e, OpError::RevocationIncomplete(c) if c.delete_errors == 1),
            "{e}"
        );
        let entries = fs
            .query_eq("auditLog", "action", "disable_account")
            .await
            .unwrap();
        assert!(
            crate::firestore::field_str(&entries[0].1, "outcome")
                .unwrap()
                .contains(
                    "sessions=0 access_tokens=0 refresh_tokens=0 query_errors=[] delete_errors=1"
                ),
            "監査ログが消せなかった件数を残さない"
        );

        fake.fail_once("DELETE", "sessions", Some("S-V"));
        assert!(
            delete_passkeys(&fs, &store, "cli", "v@example.com")
                .await
                .is_err()
        );
        // passkey の全削除は、消した後の 2 回目の失効で S-V を消している。削除の試験のために張り直す。
        store
            .save_session(Session {
                sid: "S-V".into(),
                account_id: "acc-v".into(),
                auth_time: 0,
            })
            .await
            .unwrap();
        fake.fail_once("DELETE", "sessions", Some("S-V"));
        assert!(
            delete_account(&fs, &store, "cli", "v@example.com")
                .await
                .is_err()
        );
        assert!(
            registration::get_account(&fs, "v@example.com")
                .await
                .unwrap()
                .is_some(),
            "失効しきれないままアカウントを消した"
        );
        let entries = fs
            .query_eq("auditLog", "action", "delete_account")
            .await
            .unwrap();
        assert_eq!(entries.len(), 1, "止めた削除が監査ログに残らない");
        assert!(
            crate::firestore::field_str(&entries[0].1, "outcome")
                .unwrap()
                .ends_with("delete_errors=1 deleted=false")
        );
        assert!(store.get_session("S-V").await.unwrap().is_some());

        assert!(matches!(
            delete_account(&fs, &store, "cli", "v@example.com").await,
            Ok(DeleteOutcome::Deleted(_))
        ));
        assert!(store.get_session("S-V").await.unwrap().is_none());
    }

    /// 全部の端末からのログアウトは、その人の session・access token・refresh token を全部消し、
    /// ほかの人のものは残す。凍結はせず、監査の記録に件数を残す。
    #[tokio::test]
    async fn sign_out_everywhere_revokes_only_that_persons_sessions_and_tokens_and_does_not_disable()
     {
        let (host, fs) = setup().await;
        register(&fs, "u@example.com", "acc-u").await;
        register(&fs, "other@example.com", "acc-other").await;
        let store = fstore(&host);
        for (sid, acc) in [("S-U1", "acc-u"), ("S-U2", "acc-u"), ("S-O", "acc-other")] {
            store
                .save_session(Session {
                    sid: sid.into(),
                    account_id: acc.into(),
                    auth_time: 0,
                })
                .await
                .unwrap();
        }
        for (token, acc) in [("at-u", "acc-u"), ("at-o", "acc-other")] {
            store
                .save_access_token(AccessToken {
                    token: token.into(),
                    client_id: "c".into(),
                    account_id: acc.into(),
                    scope: "openid".into(),
                    jkt: None,
                    aud: None,
                    acr: None,
                    auth_time: None,
                    authorization_details: None,
                    mandate_consumed: false,
                })
                .await
                .unwrap();
        }
        for (token, acc) in [("rt-u", "acc-u"), ("rt-o", "acc-other")] {
            store
                .save_refresh_token(RefreshToken {
                    token: token.into(),
                    client_id: "c".into(),
                    account_id: acc.into(),
                    scope: "openid".into(),
                    resource: None,
                    jkt: None,
                    acr: None,
                    auth_time: None,
                    family_id: format!("fam-{token}"),
                    used: false,
                    replaced_by: None,
                })
                .await
                .unwrap();
        }

        let out = sign_out_everywhere(&fs, &store, "acc-u", "u@example.com", "")
            .await
            .unwrap();
        assert_eq!(
            out,
            Some(RevocationCounts {
                sessions: 2,
                access_tokens: 1,
                refresh_tokens: 1,
                query_errors: vec![],
                delete_errors: 0,
            })
        );
        assert!(store.get_session("S-U1").await.unwrap().is_none());
        assert!(store.get_session("S-U2").await.unwrap().is_none());
        assert!(store.get_access_token("at-u").await.unwrap().is_none());
        assert!(store.get_refresh_token("rt-u").await.unwrap().is_none());
        assert!(store.get_session("S-O").await.unwrap().is_some());
        assert!(store.get_access_token("at-o").await.unwrap().is_some());
        assert!(store.get_refresh_token("rt-o").await.unwrap().is_some());
        let a = registration::get_account(&fs, "u@example.com")
            .await
            .unwrap()
            .unwrap();
        assert!(!a.disabled, "ログアウトで凍結した");

        let entries = fs
            .query_eq("auditLog", "action", "sign_out_everywhere")
            .await
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            crate::firestore::field_str(&entries[0].1, "actor"),
            Some("acc-u")
        );
        assert_eq!(
            crate::firestore::field_str(&entries[0].1, "result"),
            Some("done")
        );

        assert_eq!(
            sign_out_everywhere(&fs, &store, "cli", "nobody@example.com", "")
                .await
                .unwrap(),
            None
        );
    }

    /// 見つけた session を消せなかったら、全部の端末からのログアウトを完了と返さず、監査の記録に失敗と件数を残す。
    #[tokio::test]
    async fn sign_out_everywhere_that_could_not_revoke_a_session_fails() {
        let (host, fake) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host.clone());
        register(&fs, "v@example.com", "acc-v").await;
        let store = fstore(&host);
        store
            .save_session(Session {
                sid: "S-V".into(),
                account_id: "acc-v".into(),
                auth_time: 0,
            })
            .await
            .unwrap();

        fake.fail_once("DELETE", "sessions", Some("S-V"));
        let e = sign_out_everywhere(&fs, &store, "acc-v", "v@example.com", "")
            .await
            .unwrap_err();
        assert!(
            matches!(&e, OpError::RevocationIncomplete(c) if c.delete_errors == 1),
            "{e}"
        );
        let entries = fs
            .query_eq("auditLog", "action", "sign_out_everywhere")
            .await
            .unwrap();
        assert_eq!(
            crate::firestore::field_str(&entries[0].1, "result"),
            Some("failed")
        );
        assert!(
            crate::firestore::field_str(&entries[0].1, "outcome")
                .unwrap()
                .ends_with("delete_errors=1"),
            "監査の記録が消せなかった件数を残さない"
        );

        fake.fail_once("QUERY", "refreshTokens", None);
        let e = sign_out_everywhere(&fs, &store, "acc-v", "v@example.com", "")
            .await
            .unwrap_err();
        assert!(
            matches!(&e, OpError::RevocationIncomplete(c) if c.query_errors.contains(&"refreshTokens")),
            "{e}"
        );
        fake.clear_failures();

        assert!(
            sign_out_everywhere(&fs, &store, "acc-v", "v@example.com", "")
                .await
                .unwrap()
                .is_some()
        );
        assert!(store.get_session("S-V").await.unwrap().is_none());
    }

    /// passkey の全削除は、消した後にもう一度失効する。2 回目が足りなければ誤りを返す。
    #[tokio::test]
    async fn delete_passkeys_revokes_again_after_removing() {
        let (host, fake) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host.clone());
        register(&fs, "w@example.com", "acc-w").await;
        fake.fail_after(1, "QUERY", "sessions", None);
        let e = delete_passkeys(&fs, &fstore(&host), "cli", "w@example.com")
            .await
            .unwrap_err();
        assert!(e.to_string().contains("sessions"), "{e}");
        let entries = fs
            .query_eq("auditLog", "action", "delete_passkeys")
            .await
            .unwrap();
        let detail = crate::firestore::field_str(&entries[0].1, "outcome").unwrap();
        assert!(
            detail.ends_with("after_removal: sessions=0 access_tokens=0 refresh_tokens=0 query_errors=[\"sessions\"] delete_errors=0"),
            "{detail}"
        );
    }

    /// passkey の削除が途中で失敗しても、セッションとトークンは先に失効させ、監査ログも残す。
    #[tokio::test]
    async fn delete_passkeys_revokes_first_even_if_removal_fails() {
        let (host, fake) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host.clone());
        register(&fs, "lost@example.com", "acc-lost").await;
        let store = crate::firestore_store::FirestoreStore::new(std::sync::Arc::new(
            Firestore::new_for_test("proj", host.clone()),
        ));
        store
            .save_session(Session {
                sid: "S-LOST".into(),
                account_id: "acc-lost".into(),
                auth_time: 0,
            })
            .await
            .unwrap();

        fake.fail_once("PATCH", "accounts", Some("lost@example.com"));
        assert!(
            delete_passkeys(&fs, &fstore(&host), "cli", "lost@example.com")
                .await
                .is_err()
        );
        assert!(
            store.get_session("S-LOST").await.unwrap().is_none(),
            "セッションが残った"
        );
        let entries = fs
            .query_eq("auditLog", "action", "delete_passkeys")
            .await
            .unwrap();
        assert_eq!(entries.len(), 1);

        // やり直せば消える。
        fake.clear_failures();
        assert_eq!(
            delete_passkeys(&fs, &fstore(&host), "cli", "lost@example.com")
                .await
                .unwrap(),
            Some(1)
        );
        assert!(
            !registration::has_passkey(&fs, "lost@example.com")
                .await
                .unwrap()
        );
    }
}
