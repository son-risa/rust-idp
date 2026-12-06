//! 状態を変える操作の監査の記録。auditLog/{auto-id} に書く。
//! 管理画面と CLI の操作（凍結・戻す・削除・passkey の削除・管理者の付け外し・client と IAT の失効など）と、
//! 利用者の passkey の追加・削除から呼ばれる。
//!
//! 記録は変更の**前**に [`begin`] で書き、書けなければ呼び手は変更せずに断る（管理画面は 503、
//! CLI は非 0 で終わる）。変更の結果は [`finish`] で同じ記録の `result` に足す:
//! `done`（変えた。凍結は失効をやり直すので、既に凍結済みでも done）・`unchanged`（既にその状態で、変えなかった）・`refused`（守りや競合で変えなかった）・
//! `failed`（保存先の誤りで変えられなかった、または途中まで変えた。`outcome` に何が済んだかを書く）。
//! `started` のまま残った記録は、変更の後で結果を書けなかったもので、変わったかどうかは記録からは分からない。
//! 変更は済んでいるので、[`finish`] が書けなくても操作は断らない。
//!
//! 読むだけで断れるもの（対象が無い・自分自身は凍結しない など）は、変更を試みないので記録しない。

use crate::document_store::DocumentStore;
use crate::firestore;
#[cfg(all(test, feature = "gcp"))]
use crate::firestore::Firestore;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// [`begin`] で書いた記録。変更の結果を [`finish`] に渡す。
#[must_use = "変更の結果を finish で記録に足す"]
pub struct Started {
    id: String,
    action: String,
    target: String,
}

/// 変更の結果。記録の `result` に入る。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Unchanged,
    Refused,
    Failed,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Outcome::Done => "done",
            Outcome::Unchanged => "unchanged",
            Outcome::Refused => "refused",
            Outcome::Failed => "failed",
        }
    }
}

/// 変更の前に書く。actor は操作した主体（CLI なら "cli"、管理画面と利用者の画面ならその人の account_id、
/// RP なら "client:{client_id}"）、action は操作の種類（例 "disable_account"）、target は操作の対象の識別子
/// （例 account_id）、detail は人が読む補足。書けなければ Err を返す。呼び手は変更せずに断る。
pub async fn begin(
    fs: &dyn DocumentStore,
    actor: &str,
    action: &str,
    target: &str,
    detail: &str,
) -> Result<Started, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let fields = json!({
        "actor": firestore::s(actor),
        "action": firestore::s(action),
        "target": firestore::s(target),
        "detail": firestore::s(detail),
        "result": firestore::s("started"),
        "at": firestore::ts(&firestore::rfc3339(now())),
    });
    match fs.create_if_absent("auditLog", &id, fields).await {
        Ok(true) => Ok(Started {
            id,
            action: action.to_string(),
            target: target.to_string(),
        }),
        // UUIDv4 の衝突は実質起こらないが、create_if_absent は Ok(false) を返しうる。書けていないので断る。
        Ok(false) => Err(format!("audit_log: id collision {id}")),
        Err(e) => Err(format!("audit_log: {e}")),
    }
}

/// 変更の結果を記録に足す。変更は済んでいるので、書けなくてもログに出すだけにする（記録は `started` のまま残る）。
pub async fn finish(fs: &dyn DocumentStore, started: Started, result: Outcome, outcome: &str) {
    let fields = json!({
        "result": firestore::s(result.as_str()),
        "outcome": firestore::s(outcome),
    });
    if let Err(e) = fs.update_fields("auditLog", &started.id, fields).await {
        tracing::error!(
            "audit_log: result not written action={} target={} id={}: {e}",
            started.action,
            started.target,
            started.id
        );
    }
}

/// 前提条件つきの書き込み（負けたら Ok(false)）の結果を記録に足す。
pub async fn finish_cas(fs: &dyn DocumentStore, rec: Started, r: &Result<bool, String>) {
    let (result, outcome) = match r {
        Ok(true) => (Outcome::Done, ""),
        Ok(false) => (Outcome::Refused, "conflict"),
        Err(e) => (Outcome::Failed, e.as_str()),
    };
    finish(fs, rec, result, outcome).await;
}

/// 消す・使い切る操作（無ければ Ok(false)）の結果を記録に足す。
pub async fn finish_removal(fs: &dyn DocumentStore, rec: Started, r: &Result<bool, String>) {
    let (result, outcome) = match r {
        Ok(true) => (Outcome::Done, ""),
        Ok(false) => (Outcome::Unchanged, "not_found"),
        Err(e) => (Outcome::Failed, e.as_str()),
    };
    finish(fs, rec, result, outcome).await;
}

pub struct AuditEntry {
    pub actor: String,
    pub action: String,
    pub target: String,
    pub detail: String,
    /// 空なら、結果を持たない形の頃の記録。
    pub result: String,
    pub outcome: String,
    pub at: u64,
}

impl AuditEntry {
    /// 画面の「詳細」の欄に出す文。結果を持つ記録は、補足の後ろに結果を足す。
    pub fn details_shown(&self) -> String {
        match (self.result.as_str(), self.outcome.as_str()) {
            ("", _) => self.detail.clone(),
            (r, "") => format!("{} [{r}]", self.detail),
            (r, o) => format!("{} [{r}] {o}", self.detail),
        }
    }
}

fn parse_entry(fields: &serde_json::Value) -> AuditEntry {
    AuditEntry {
        actor: firestore::field_str(fields, "actor")
            .unwrap_or("")
            .to_string(),
        action: firestore::field_str(fields, "action")
            .unwrap_or("")
            .to_string(),
        target: firestore::field_str(fields, "target")
            .unwrap_or("")
            .to_string(),
        detail: firestore::field_str(fields, "detail")
            .unwrap_or("")
            .to_string(),
        result: firestore::field_str(fields, "result")
            .unwrap_or("")
            .to_string(),
        outcome: firestore::field_str(fields, "outcome")
            .unwrap_or("")
            .to_string(),
        at: firestore::field_ts_secs(fields, "at").unwrap_or(0),
    }
}

/// 全体の直近N件（新しい順）。auditLog は書き込みが積み重なり続ける唯一のコレクションの
/// ため、コレクション全体は取得せず Firestore 側で絞り込む（list_recent_ordered）。
pub async fn list_recent(fs: &dyn DocumentStore, limit: u32) -> Result<Vec<AuditEntry>, String> {
    let rows = fs.list_recent_ordered("auditLog", "at", limit).await?;
    Ok(rows.iter().map(|(_, fields)| parse_entry(fields)).collect())
}

/// 特定target（例: account_id）に紐づく履歴（新しい順）。1対象分に限定されるため既存の
/// query_eq + クライアント側ソートで十分。
pub async fn list_for_target(
    fs: &dyn DocumentStore,
    target: &str,
) -> Result<Vec<AuditEntry>, String> {
    let rows = fs.query_eq("auditLog", "target", target).await?;
    let mut entries: Vec<AuditEntry> = rows.iter().map(|(_, fields)| parse_entry(fields)).collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.at));
    Ok(entries)
}

#[cfg(all(test, feature = "gcp"))]
mod tests {
    use super::*;
    use crate::firestore::fake_firestore;

    /// begin() は at に now()(秒精度)しか使えず、同一テスト内で連続記録すると同一秒に
    /// なりうるため、順序を厳密に検証したいテストでは at を明示指定して直接書き込む。
    async fn record_at(fs: &dyn DocumentStore, action: &str, target: &str, at: u64) {
        fs.set_doc(
            "auditLog",
            &uuid::Uuid::new_v4().to_string(),
            json!({
                "actor": firestore::s("cli"),
                "action": firestore::s(action),
                "target": firestore::s(target),
                "detail": firestore::s(""),
                "at": firestore::ts(&firestore::rfc3339(at)),
            }),
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn list_recent_returns_newest_first_and_respects_limit() {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        record_at(&fs, "grant_admin", "acc-1", 100).await;
        record_at(&fs, "revoke_admin", "acc-1", 300).await;
        record_at(&fs, "disable_account", "acc-2", 200).await;

        let recent = list_recent(&fs, 2).await.unwrap();
        assert_eq!(recent.len(), 2, "limitで絞られること");
        assert_eq!(recent[0].action, "revoke_admin", "at=300が最新");
        assert_eq!(recent[1].action, "disable_account", "at=200が次");
    }

    #[tokio::test]
    async fn list_for_target_filters_and_sorts_newest_first() {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        record_at(&fs, "grant_admin", "acc-x", 100).await;
        record_at(&fs, "revoke_admin", "acc-x", 300).await;
        record_at(&fs, "disable_account", "acc-y", 200).await;

        let for_x = list_for_target(&fs, "acc-x").await.unwrap();
        assert_eq!(for_x.len(), 2, "acc-yのエントリは含まれない");
        assert_eq!(for_x[0].action, "revoke_admin", "新しい順であること");
        assert_eq!(for_x[1].action, "grant_admin");
        assert!(list_for_target(&fs, "acc-none").await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn list_recent_empty_when_no_entries() {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        assert!(list_recent(&fs, 200).await.unwrap().is_empty());
    }
}
