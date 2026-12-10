//! Firestore 最小クライアント（REST + metadata サーバのアクセストークン）。
//! Cloud Run のデフォルト SA で 1 ドキュメント単位の set/get/delete のみ提供する。
//!
//! `FIRESTORE_EMULATOR_HOST`（例: `127.0.0.1:8180`）が設定されていれば、公式 SDK 群と同じ
//! 慣習に従いエミュレータへ向く（`firebase emulators:start --only firestore` 等が export する
//! 値をそのまま使える）。エミュレータ実行時は metadata サーバへは一切アクセスしない
//! （ローカルに metadata サーバは存在せず、実 GCP にも絶対に飛ばさないための分岐）。
//!
//! `FIRESTORE_DATABASE_ID`（例: `staging`）が設定されていれば、`(default)` ではなく
//! その名前付きデータベースへ向く。本番と検証環境で同一プロジェクト内の別データベースを
//! 使い分け、staging での動作確認が本番データに一切触れないようにするための分離。

#[cfg(feature = "gcp")]
use crate::document_store::DocumentStore;
#[cfg(feature = "gcp")]
use base64::Engine;
use serde_json::{Value, json};
#[cfg(feature = "gcp")]
use std::sync::Mutex;
#[cfg(feature = "gcp")]
use std::time::{Duration, Instant};

#[cfg(feature = "gcp")]
pub struct Firestore {
    project: String,
    database: String,
    http: reqwest::Client,
    token: Mutex<Option<(String, Instant)>>,
    emulator_host: Option<String>,
}

/// 型付きフィールド値のヘルパー（Firestore REST の Value 表現）。
pub fn s(v: &str) -> Value {
    json!({ "stringValue": v })
}
pub fn ts(v: &str) -> Value {
    json!({ "timestampValue": v })
}
pub fn b(v: bool) -> Value {
    json!({ "booleanValue": v })
}
pub fn int(v: u64) -> Value {
    json!({ "integerValue": v.to_string() })
}

/// fields から整数値（integerValue は文字列で来る）。
pub fn field_u64(fields: &Value, name: &str) -> Option<u64> {
    fields
        .get(name)?
        .get("integerValue")?
        .as_str()?
        .parse()
        .ok()
}

/// fields から bool。未存在は None（呼び出し側が unwrap_or(false) する）。
pub fn field_bool(fields: &Value, name: &str) -> Option<bool> {
    fields.get(name)?.get("booleanValue")?.as_bool()
}

/// fields から timestampValue を epoch 秒で。
pub fn field_ts_secs(fields: &Value, name: &str) -> Option<u64> {
    Some(parse_rfc3339_secs(
        fields.get(name)?.get("timestampValue")?.as_str()?,
    ))
}

/// runQuery のレスポンス(`[{document:{name,fields}}, ...]` 形式)をパースする共通処理。
/// query_eq / list_recent_ordered の両方から使う。
#[cfg(feature = "gcp")]
fn parse_run_query_response(arr: &Value) -> Vec<(String, Value)> {
    arr.as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let doc = row.get("document")?;
                    let name = doc.get("name")?.as_str()?;
                    let id = name.rsplit('/').next()?.to_string();
                    let fields = doc.get("fields").cloned().unwrap_or(json!({}));
                    Some((id, fields))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// RFC3339 (UTC, 秒精度) を epoch 秒から組み立てる。chrono を入れずに済ます。
pub fn rfc3339(epoch_secs: u64) -> String {
    // 1970-01-01 起点の日付計算。
    let days = epoch_secs / 86400;
    let rem = epoch_secs % 86400;
    let (h, mi, sec) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, mo, d) = civil_from_days(days as i64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}Z")
}

// Howard Hinnant の civil_from_days アルゴリズム。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// RFC3339 (秒精度, 末尾 Z) を epoch 秒へ。失敗時 0。
pub fn parse_rfc3339_secs(s: &str) -> u64 {
    if s.len() < 19 {
        return 0;
    }
    let num = |a: usize, b: usize| -> i64 { s[a..b].parse().unwrap_or(0) };
    let (y, mo, d) = (num(0, 4), num(5, 7), num(8, 10));
    let (h, mi, sec) = (num(11, 13), num(14, 16), num(17, 19));
    days_from_civil(y, mo as u32, d as u32) as u64 * 86400
        + (h as u64) * 3600
        + (mi as u64) * 60
        + sec as u64
}

/// parse_rfc3339_secs と同じ読み。ただし `YYYY-MM-DDTHH:MM:SS` の形でない・1970 年より前なら None（0 と取り違えない）。
pub fn parse_rfc3339_secs_checked(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    let shape_ok = b.len() >= 19
        && b[..19].iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            _ => c.is_ascii_digit(),
        });
    (shape_ok && &s[..4] >= "1970").then(|| parse_rfc3339_secs(s))
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg(feature = "gcp")]
fn enc(id: &str) -> String {
    // ドキュメント ID をパスに埋めるため最小限の percent-encode（'@' '/' 等）。
    id.bytes()
        .map(|c| match c {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (c as char).to_string()
            }
            _ => format!("%{c:02X}"),
        })
        .collect()
}

/// 空文字列(未設定同然)を "(default)" へフォールバックせず素通しすると databases// の
/// ような壊れた URL になり全リクエストが失敗するため、空も未設定扱いにする。
/// env を直接読まない純粋関数にしているのは、値を変えたテストで set_var（並行テスト間で
/// 競合する）を使わずに済ませるため。
#[cfg(feature = "gcp")]
fn resolve_database(raw: Result<String, std::env::VarError>) -> String {
    raw.ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "(default)".into())
}

/// Firestore への 1 回の要求の時間の上限。応答が返らない要求で、呼び出し（失効の走査・ローテーション）が止まり続けない。
#[cfg(feature = "gcp")]
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(feature = "gcp")]
fn http_client() -> reqwest::Client {
    crate::http::builder()
        .timeout(HTTP_TIMEOUT)
        .build()
        .expect("reqwest client")
}

/// Firestore の [`DocumentStore`]。各操作は同じ名前の method（REST の 1 往復）をそのまま呼ぶ。
#[cfg(feature = "gcp")]
#[async_trait::async_trait]
impl DocumentStore for Firestore {
    async fn set_doc(&self, col: &str, id: &str, fields: Value) -> Result<(), String> {
        Firestore::set_doc(self, col, id, fields).await
    }
    async fn update_field(
        &self,
        col: &str,
        id: &str,
        field: &str,
        value: Value,
    ) -> Result<(), String> {
        Firestore::update_field(self, col, id, field, value).await
    }
    async fn update_fields(&self, col: &str, id: &str, fields: Value) -> Result<(), String> {
        Firestore::update_fields(self, col, id, fields).await
    }
    async fn merge_fields(
        &self,
        col: &str,
        id: &str,
        fields: Value,
        remove: &[String],
    ) -> Result<(), String> {
        Firestore::merge_fields(self, col, id, fields, remove).await
    }
    async fn get_doc(&self, col: &str, id: &str) -> Result<Option<Value>, String> {
        Firestore::get_doc(self, col, id).await
    }
    async fn get_doc_with_update_time(
        &self,
        col: &str,
        id: &str,
    ) -> Result<Option<(Value, String)>, String> {
        Firestore::get_doc_with_update_time(self, col, id).await
    }
    async fn set_doc_if_unchanged(
        &self,
        col: &str,
        id: &str,
        fields: Value,
        update_time: &str,
    ) -> Result<bool, String> {
        Firestore::set_doc_if_unchanged(self, col, id, fields, update_time).await
    }
    async fn create_if_absent(&self, col: &str, id: &str, fields: Value) -> Result<bool, String> {
        Firestore::create_if_absent(self, col, id, fields).await
    }
    async fn delete_doc_if_unchanged(
        &self,
        col: &str,
        id: &str,
        update_time: &str,
    ) -> Result<bool, String> {
        Firestore::delete_doc_if_unchanged(self, col, id, update_time).await
    }
    async fn take_doc(&self, col: &str, id: &str) -> Result<Option<Value>, String> {
        Firestore::take_doc(self, col, id).await
    }
    async fn query_eq(
        &self,
        col: &str,
        field: &str,
        value: &str,
    ) -> Result<Vec<(String, Value)>, String> {
        Firestore::query_eq(self, col, field, value).await
    }
    async fn list_recent_ordered(
        &self,
        col: &str,
        order_field: &str,
        limit: u32,
    ) -> Result<Vec<(String, Value)>, String> {
        Firestore::list_recent_ordered(self, col, order_field, limit).await
    }
    async fn list_collection(&self, col: &str) -> Result<Vec<(String, Value, String)>, String> {
        Firestore::list_collection(self, col).await
    }
    async fn delete_doc(&self, col: &str, id: &str) -> Result<(), String> {
        Firestore::delete_doc(self, col, id).await
    }
}

#[cfg(feature = "gcp")]
impl Firestore {
    pub fn new(project: impl Into<String>) -> Self {
        let project = project.into();
        let database = resolve_database(std::env::var("FIRESTORE_DATABASE_ID"));
        // grant-admin 等の管理系CLIは起動が一瞬で終わり tracing 初期化前に走るため、
        // どの project/database へ書き込んだかが分かる唯一の手段として常に出す。
        eprintln!("firestore: project={project} database={database}");
        Self::build(
            project,
            database,
            std::env::var("FIRESTORE_EMULATOR_HOST").ok(),
        )
    }

    fn build(project: String, database: String, emulator_host: Option<String>) -> Self {
        Self {
            project,
            database,
            http: http_client(),
            token: Mutex::new(None),
            emulator_host,
        }
    }

    /// テスト専用: プロセス全体のグローバル状態である環境変数を触らずに、任意のホストへ向ける。
    /// 並行実行されるテストが FIRESTORE_EMULATOR_HOST の set/unset で競合するのを避けるため。
    #[cfg(test)]
    pub(crate) fn new_for_test(
        project: impl Into<String>,
        emulator_host: impl Into<String>,
    ) -> Self {
        Self::build(
            project.into(),
            "(default)".into(),
            Some(emulator_host.into()),
        )
    }

    pub(crate) fn project(&self) -> &str {
        &self.project
    }

    pub(crate) async fn token(&self) -> Result<String, String> {
        // エミュレータは Authorization の中身を検証しない。ここで即 return することで
        // metadata サーバへの到達を試みない（ローカルには無いので失敗するだけ）。
        if self.emulator_host.is_some() {
            return Ok("owner".to_string());
        }
        {
            let g = self.token.lock().unwrap();
            if let Some((t, exp)) = g.as_ref()
                && *exp > Instant::now()
            {
                return Ok(t.clone());
            }
        }
        let resp = self
            .http
            .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
            .header("Metadata-Flavor", "Google")
            .send()
            .await
            .map_err(|e| format!("metadata: {e}"))?;
        let j: Value = resp
            .json()
            .await
            .map_err(|e| format!("metadata json: {e}"))?;
        let tok = j["access_token"]
            .as_str()
            .ok_or("no access_token")?
            .to_string();
        let ttl = j["expires_in"].as_u64().unwrap_or(3000);
        *self.token.lock().unwrap() = Some((
            tok.clone(),
            Instant::now() + Duration::from_secs(ttl.saturating_sub(60)),
        ));
        Ok(tok)
    }

    // エミュレータ設定時は http://{host} へ、それ以外は実 Firestore へ。REST パス形状は同一。
    fn base_url(&self) -> String {
        self.base_url_or("firestore.googleapis.com")
    }

    /// Firestore 以外の Google API（fcm.rs 等）向け。エミュレータ設定時は同じテスト用サーバへ、
    /// それ以外は指定した実ホストへ向ける。`Firestore` は project/token を一元管理する薄い
    /// ハブとして使われているため、外部 API 呼び出し側もここ経由でホスト切替を再利用する。
    pub(crate) fn base_url_or(&self, real_host: &str) -> String {
        match &self.emulator_host {
            Some(host) => format!("http://{host}"),
            None => format!("https://{real_host}"),
        }
    }

    // ドキュメント URL にはドキュメント ID が入る。ID は accounts/profiles では email/sub（＝PII）。
    // reqwest の Error::Display は URL を ` for url (...)` として必ず付加する（0.12 系）ため、
    // この URL を使う送受信エラーは必ず `e.without_url()` でログから ID を落とす。
    fn doc_url(&self, col: &str, id: &str) -> String {
        format!(
            "{}/v1/projects/{}/databases/{}/documents/{}/{}",
            self.base_url(),
            self.project,
            self.database,
            col,
            enc(id),
        )
    }

    /// 指定 ID で create/update（PATCH は冪等）。
    pub async fn set_doc(&self, col: &str, id: &str, fields: Value) -> Result<(), String> {
        let tok = self.token().await?;
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .bearer_auth(tok)
            .json(&json!({ "fields": fields }))
            .send()
            .await
            .map_err(|e| format!("set: {}", e.without_url()))?;
        if r.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "set {} {}",
                r.status(),
                r.text().await.unwrap_or_default()
            ))
        }
    }

    /// 指定した1フィールドだけを部分更新する(updateMask)。他のフィールドには一切触れない。
    /// `set_doc` は毎回全フィールドを送る全体置換のため、同じドキュメントへ複数の書き込み経路が
    /// 並行して「読む→1フィールドだけ変える→全体を書き戻す」をやると、後勝ちの書き込みが
    /// 相手の変更（別フィールド）を丸ごと巻き戻す事故になる。updateTime による楽観ロックCASで
    /// 守る手もあるが、実 Firestore エミュレータは updateTime の一致判定を正しく実装しておらず
    /// 常に precondition failed になる（curl で確認済み。exists 判定は正常）ため、ここでは
    /// フィールド単位の部分更新そのもので競合を起こさない設計にする。ドキュメントが存在しない
    /// 場合はエラーにする（新規作成はしない。呼び出し側は既存ドキュメントの更新用に使うこと）。
    pub async fn update_field(
        &self,
        col: &str,
        id: &str,
        field: &str,
        value: Value,
    ) -> Result<(), String> {
        let tok = self.token().await?;
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .query(&[
                ("updateMask.fieldPaths", field),
                ("currentDocument.exists", "true"),
            ])
            .bearer_auth(tok)
            .json(&json!({ "fields": { field: value } }))
            .send()
            .await
            .map_err(|e| format!("update_field: {}", e.without_url()))?;
        if r.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "update_field {} {}",
                r.status(),
                r.text().await.unwrap_or_default()
            ))
        }
    }

    /// update_field の複数フィールド版（fields の各キーだけを書く。文書が無ければ誤り）。
    pub async fn update_fields(&self, col: &str, id: &str, fields: Value) -> Result<(), String> {
        let tok = self.token().await?;
        let mut q: Vec<(&str, String)> = vec![("currentDocument.exists", "true".into())];
        for k in fields.as_object().into_iter().flat_map(|o| o.keys()) {
            q.push(("updateMask.fieldPaths", k.clone()));
        }
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .query(&q)
            .bearer_auth(tok)
            .json(&json!({ "fields": fields }))
            .send()
            .await
            .map_err(|e| format!("update_fields: {}", e.without_url()))?;
        if r.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "update_fields {} {}",
                r.status(),
                r.text().await.unwrap_or_default()
            ))
        }
    }

    /// ドキュメントの fields を返す（無ければ None）。
    pub async fn get_doc(&self, col: &str, id: &str) -> Result<Option<Value>, String> {
        let tok = self.token().await?;
        let r = self
            .http
            .get(self.doc_url(col, id))
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| format!("get: {}", e.without_url()))?;
        if r.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !r.status().is_success() {
            return Err(format!("get {}", r.status()));
        }
        let j: Value = r
            .json()
            .await
            .map_err(|e| format!("get json: {}", e.without_url()))?;
        Ok(j.get("fields").cloned())
    }

    /// fields と updateTime を返す（楽観ロック用）。
    pub async fn get_doc_with_update_time(
        &self,
        col: &str,
        id: &str,
    ) -> Result<Option<(Value, String)>, String> {
        let tok = self.token().await?;
        let r = self
            .http
            .get(self.doc_url(col, id))
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| format!("get: {}", e.without_url()))?;
        if r.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !r.status().is_success() {
            return Err(format!("get {}", r.status()));
        }
        let j: Value = r
            .json()
            .await
            .map_err(|e| format!("get json: {}", e.without_url()))?;
        let fields = j.get("fields").cloned().unwrap_or(Value::Null);
        // 空の updateTime で CAS すると、Firestore は不正な要求として断る。読みの段階で誤りにする。
        let update_time = j
            .get("updateTime")
            .and_then(|v| v.as_str())
            .ok_or("get: no updateTime")?
            .to_string();
        Ok(Some((fields, update_time)))
    }

    /// updateTime が一致するときだけ全体置換する（compare-and-set）。
    /// 一致＝成功で Ok(true)、別の書き込みで更新済み（FAILED_PRECONDITION）なら Ok(false)。
    /// CIBA の「先勝ち」状態遷移に使う。
    pub async fn set_doc_if_unchanged(
        &self,
        col: &str,
        id: &str,
        fields: Value,
        update_time: &str,
    ) -> Result<bool, String> {
        let tok = self.token().await?;
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .query(&[("currentDocument.updateTime", update_time)])
            .bearer_auth(tok)
            .json(&json!({ "fields": fields }))
            .send()
            .await
            .map_err(|e| format!("cas: {}", e.without_url()))?;
        if r.status().is_success() {
            return Ok(true);
        }
        // updateTime 不一致（他者が先に更新）は FAILED_PRECONDITION（400/409）。レースに負けた。
        precondition_lost(r, "cas").await
    }

    /// ドキュメントが存在しないときだけ作成する（atomic な単回作成）。
    /// 作成できたら Ok(true)、既に存在（ALREADY_EXISTS / FAILED_PRECONDITION）なら Ok(false)。
    /// jti / nonce の分散リプレイ防止に使う（インスタンス跨ぎで単回を保証）。
    pub async fn create_if_absent(
        &self,
        col: &str,
        id: &str,
        fields: Value,
    ) -> Result<bool, String> {
        let tok = self.token().await?;
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .query(&[("currentDocument.exists", "false")])
            .bearer_auth(tok)
            .json(&json!({ "fields": fields }))
            .send()
            .await
            .map_err(|e| format!("create_if_absent: {}", e.without_url()))?;
        if r.status().is_success() {
            return Ok(true);
        }
        precondition_lost(r, "create_if_absent").await
    }

    /// updateTime が一致するときだけ削除する（compare-and-set 削除）。
    /// 削除できたら Ok(true)、他者が先に更新/削除（FAILED_PRECONDITION / NOT_FOUND）なら Ok(false)。
    /// CIBA poll の「承認の単回消費」を原子的に行うために使う。
    pub async fn delete_doc_if_unchanged(
        &self,
        col: &str,
        id: &str,
        update_time: &str,
    ) -> Result<bool, String> {
        let tok = self.token().await?;
        let r = self
            .http
            .delete(self.doc_url(col, id))
            .query(&[("currentDocument.updateTime", update_time)])
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| format!("cas delete: {}", e.without_url()))?;
        if r.status().is_success() {
            return Ok(true);
        }
        precondition_lost(r, "cas delete").await
    }

    /// updateTime CAS で単回削除し、削除直前の fields を返す。並行リクエスト/リプレイでは
    /// 高々 1 回だけ Some を返す（未存在・CAS 負けは None、ストアのエラーは Err）。単回消費の原始操作。
    pub async fn take_doc(&self, col: &str, id: &str) -> Result<Option<Value>, String> {
        let Some((fields, update_time)) = self.get_doc_with_update_time(col, id).await? else {
            return Ok(None);
        };
        Ok(self
            .delete_doc_if_unchanged(col, id, &update_time)
            .await?
            .then_some(fields))
    }

    /// 単一フィールド完全一致のクエリ。各ドキュメントの (id, fields) を返す。
    pub async fn query_eq(
        &self,
        col: &str,
        field: &str,
        value: &str,
    ) -> Result<Vec<(String, Value)>, String> {
        let tok = self.token().await?;
        let url = format!(
            "{}/v1/projects/{}/databases/{}/documents:runQuery",
            self.base_url(),
            self.project,
            self.database
        );
        let body = json!({
            "structuredQuery": {
                "from": [{ "collectionId": col }],
                "where": {
                    "fieldFilter": {
                        "field": { "fieldPath": field },
                        "op": "EQUAL",
                        "value": { "stringValue": value }
                    }
                }
            }
        });
        let r = self
            .http
            .post(url)
            .bearer_auth(tok)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("query: {e}"))?;
        if !r.status().is_success() {
            return Err(format!("query {}", r.status()));
        }
        let arr: Value = r.json().await.map_err(|e| format!("query json: {e}"))?;
        Ok(parse_run_query_response(&arr))
    }

    /// 直近N件を新しい順で返す(runQueryのorderBy+limit)。単調増加しうる唯一のコレクション
    /// auditLog専用（他のコレクションは数十件規模を想定しており list_collection で足りる）。
    /// 全件取得してからソートするのではなく、Firestore側で絞ってから返す。
    /// order_field は秒精度なので、同一秒に複数件書き込まれるとタイが起きる。__name__
    /// (ドキュメントID)を副次キーにして、limit境界の結果が呼び出しごとに変わらないようにする。
    pub async fn list_recent_ordered(
        &self,
        col: &str,
        order_field: &str,
        limit: u32,
    ) -> Result<Vec<(String, Value)>, String> {
        let tok = self.token().await?;
        let url = format!(
            "{}/v1/projects/{}/databases/{}/documents:runQuery",
            self.base_url(),
            self.project,
            self.database
        );
        let body = json!({
            "structuredQuery": {
                "from": [{ "collectionId": col }],
                "orderBy": [
                    { "field": { "fieldPath": order_field }, "direction": "DESCENDING" },
                    { "field": { "fieldPath": "__name__" }, "direction": "DESCENDING" }
                ],
                "limit": limit
            }
        });
        let r = self
            .http
            .post(url)
            .bearer_auth(tok)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("query: {e}"))?;
        if !r.status().is_success() {
            return Err(format!("query {}", r.status()));
        }
        let arr: Value = r.json().await.map_err(|e| format!("query json: {e}"))?;
        Ok(parse_run_query_response(&arr))
    }

    /// コレクション内の全ドキュメントを列挙する(nextPageTokenを内部でループ処理)。
    /// 数十件規模のコレクション(accounts/clients/dcrTokens)向け。単調増加しうる
    /// auditLogには使わない(list_recent_orderedを使うこと)。
    pub async fn list_collection(&self, col: &str) -> Result<Vec<(String, Value, String)>, String> {
        // 「数十件規模」という利用想定に対して十分すぎる余裕を持たせつつ、テストで複数ページの
        // ループ動作を現実的なドキュメント数で再現できる大きさにする。
        const PAGE_SIZE: u32 = 100;
        let mut out = Vec::new();
        let mut page_token: Option<String> = None;
        loop {
            let tok = self.token().await?;
            let url = format!(
                "{}/v1/projects/{}/databases/{}/documents/{}",
                self.base_url(),
                self.project,
                self.database,
                col
            );
            // pageToken は不透明なトークンで '+' '=' 等を含みうるため、生の文字列連結ではなく
            // reqwest の .query() に通して正しく percent-encode させる(update_field と同じ流儀)。
            let mut query: Vec<(&str, String)> = vec![("pageSize", PAGE_SIZE.to_string())];
            if let Some(pt) = &page_token {
                query.push(("pageToken", pt.clone()));
            }
            let r = self
                .http
                .get(url)
                .query(&query)
                .bearer_auth(tok)
                .send()
                .await
                .map_err(|e| format!("list: {}", e.without_url()))?;
            if !r.status().is_success() {
                return Err(format!("list {}", r.status()));
            }
            let j: Value = r
                .json()
                .await
                .map_err(|e| format!("list json: {}", e.without_url()))?;
            for doc in j
                .get("documents")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                let name = match doc.get("name").and_then(|v| v.as_str()) {
                    Some(n) => n,
                    None => continue,
                };
                let id = match name.rsplit('/').next() {
                    Some(i) => i.to_string(),
                    None => continue,
                };
                let fields = doc.get("fields").cloned().unwrap_or(json!({}));
                let update_time = doc
                    .get("updateTime")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                out.push((id, fields, update_time));
            }
            page_token = j
                .get("nextPageToken")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from);
            if page_token.is_none() {
                break;
            }
        }
        Ok(out)
    }

    /// Secret Manager の最新バージョンを読む（metadata トークンを流用）。
    /// 存在しない/権限なしは Ok(None)。payload は UTF-8 文字列として返す。
    pub async fn access_secret(&self, name: &str) -> Result<Option<String>, String> {
        let tok = self.token().await?;
        let url = format!(
            "https://secretmanager.googleapis.com/v1/projects/{}/secrets/{}/versions/latest:access",
            self.project, name,
        );
        let r = self
            .http
            .get(url)
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| format!("secret: {e}"))?;
        if r.status() == reqwest::StatusCode::NOT_FOUND
            || r.status() == reqwest::StatusCode::FORBIDDEN
        {
            return Ok(None);
        }
        if !r.status().is_success() {
            return Err(format!("secret {}", r.status()));
        }
        let j: Value = r.json().await.map_err(|e| format!("secret json: {e}"))?;
        let data_b64 = j["payload"]["data"]
            .as_str()
            .ok_or("secret: no payload.data")?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data_b64)
            .map_err(|e| format!("secret b64: {e}"))?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }

    pub async fn delete_doc(&self, col: &str, id: &str) -> Result<(), String> {
        let tok = self.token().await?;
        let r = self
            .http
            .delete(self.doc_url(col, id))
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| format!("delete: {}", e.without_url()))?;
        if r.status().is_success() || r.status() == reqwest::StatusCode::NOT_FOUND {
            Ok(())
        } else {
            Err(format!("delete {}", r.status()))
        }
    }

    /// 指定フィールドのみを部分更新（updateMask 付き PATCH）。他フィールドは保持される。
    /// set_doc は updateMask 無しで全体置換になるため、既存ドキュメントへの追記はこちらを使う。
    pub async fn merge_doc(&self, col: &str, id: &str, fields: Value) -> Result<(), String> {
        self.merge_fields(col, id, fields, &[]).await
    }

    /// merge_doc に加え、`remove` のフィールドを消す（updateMask に在って fields に無いフィールドは消える）。
    /// 文書が無ければ作る。
    pub async fn merge_fields(
        &self,
        col: &str,
        id: &str,
        fields: Value,
        remove: &[String],
    ) -> Result<(), String> {
        let tok = self.token().await?;
        let keys: Vec<String> = fields
            .as_object()
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default();
        let query: Vec<(&str, &str)> = keys
            .iter()
            .chain(remove)
            .map(|k| ("updateMask.fieldPaths", k.as_str()))
            .collect();
        let r = self
            .http
            .patch(self.doc_url(col, id))
            .query(&query)
            .bearer_auth(tok)
            .json(&json!({ "fields": fields }))
            .send()
            .await
            .map_err(|e| format!("merge: {}", e.without_url()))?;
        if r.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "merge {} {}",
                r.status(),
                r.text().await.unwrap_or_default()
            ))
        }
    }
}

/// fields から文字列値を取り出す。
/// 前提条件つきの書き込みが断られたとき、競合に負けたのか（Ok(false)）、要求そのものが誤りなのか（Err）を
/// 本文の status で分ける。HTTP の番号だけだと、不正な要求の 400 INVALID_ARGUMENT も「負けた」になる。
/// 実 Firestore で確かめた返し方: updateTime の不一致（消えた文書も含む）は 400 FAILED_PRECONDITION、
/// exists=false で既に在れば 409 ALREADY_EXISTS。
#[cfg(feature = "gcp")]
async fn precondition_lost(r: reqwest::Response, what: &str) -> Result<bool, String> {
    let code = r.status();
    let body: Value = r.json().await.unwrap_or(Value::Null);
    match body["error"]["status"].as_str() {
        Some("FAILED_PRECONDITION" | "ALREADY_EXISTS" | "ABORTED" | "NOT_FOUND") => Ok(false),
        other => Err(format!("{what} {code} {}", other.unwrap_or("-"))),
    }
}

pub fn field_str<'a>(fields: &'a Value, name: &str) -> Option<&'a str> {
    fields.get(name)?.get("stringValue")?.as_str()
}

/// firestore.rs / fcm.rs のクライアント側ロジック（プリコンディションの送信・レスポンス解釈・
/// 送信先ホストの切替）を検証するための最小フェイクサーバ。`firestore::tests` と `fcm::tests`
/// の双方から再利用するため、`mod tests` の外に置く。
///
/// なぜ実 Firestore エミュレータを使わないか: 手元の Firestore エミュレータは
/// `currentDocument.updateTime` による楽観ロック CAS を正しく実装していない
/// （RFC3339 文字列を数値バージョンとして誤解釈し、常に FAILED_PRECONDITION になる。
/// `currentDocument.exists=false` の CAS は正常動作することを curl で確認済み）。
/// CIBA 承認・リフレッシュトークンのローテーション検知・RAR mandate の単回消費など、
/// この「先勝ち」機構に依存するコードの安全性は本番の生 Firestore が正しく実装している
/// 前提に立っており、その前提自体はここでは検証しない（Google の REST API 契約として
/// 別途信頼する）。ここで検証するのは「クライアント側(このクレート)がプリコンディションを
/// 正しく送り、勝敗のレスポンスを正しく解釈するか」「fcm.rs が Firestore とは別ホストへ
/// 正しく POST するか」という、実際にこのコードベースがバグを混入しうる部分に限定する。
// gcp は内側に書く。外側を #[cfg(test)] だけにしておくと、経路の照合の試験（web/routes_tests.rs）が試験の mod として除ける。
#[allow(clippy::mixed_attributes_style)]
#[cfg(test)]
pub(crate) mod fake_firestore {
    #![cfg(feature = "gcp")]
    use axum::extract::{Path, Query, State};
    use axum::http::StatusCode;
    use axum::response::{IntoResponse, Response};
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use serde_json::{Value, json};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    struct Doc {
        fields: Value,
        update_time: u64,
    }

    type Gate = (Arc<tokio::sync::Notify>, Arc<tokio::sync::Notify>);

    /// 課金の単位で数えた、文書の操作の種類。
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Op {
        Read,
        Write,
        Delete,
    }
    /// (メソッド, col, id, 返す状態の番号, 合っても見送る残りの回数)
    type Failure = (&'static str, String, Option<String>, StatusCode, usize);

    #[derive(Default)]
    pub struct FakeState {
        /// 門: (メソッド, col, id) の要求が届いたら reached を鳴らし、release まで止める（並走の順を固定する）。
        gates: Mutex<HashMap<(&'static str, String, String), Gate>>,
        docs: Mutex<HashMap<(String, String), Doc>>,
        next_version: Mutex<u64>,
        /// fcm.rs の send() が投げた message body をそのまま記録する（identifier 一貫性の検証用）。
        fcm_sent: Mutex<Vec<Value>>,
        /// FCM が 404（UNREGISTERED）を返す token。
        fcm_unregistered: Mutex<Vec<String>>,
        /// 失敗の注入: (メソッド, col, id) に合う次の要求に 1 回だけ、その状態の番号を返す。id が None なら col の全ての id に合う。
        failures: Mutex<Vec<Failure>>,
        /// 受けた要求を Firestore の課金の数え方で数えた記録（1 件が 1 回）。注入した失敗は数えない。
        ops: Mutex<Vec<(Op, String)>>,
    }

    impl FakeState {
        fn next(&self) -> u64 {
            let mut n = self.next_version.lock().unwrap();
            *n += 1;
            *n
        }

        fn count(&self, op: Op, col: &str, n: usize) {
            let mut ops = self.ops.lock().unwrap();
            for _ in 0..n {
                ops.push((op, col.to_string()));
            }
        }

        /// ここまでの操作の記録を取り出して空にする。
        pub fn take_ops(&self) -> Vec<(Op, String)> {
            std::mem::take(&mut *self.ops.lock().unwrap())
        }

        pub fn clear_failures(&self) {
            self.failures.lock().unwrap().clear();
        }

        pub fn doc_ids(&self, col: &str) -> Vec<String> {
            self.docs
                .lock()
                .unwrap()
                .keys()
                .filter(|(c, _)| c == col)
                .map(|(_, id)| id.clone())
                .collect()
        }

        pub fn all_doc_keys(&self) -> Vec<(String, String)> {
            self.docs.lock().unwrap().keys().cloned().collect()
        }

        pub fn fcm_unregister(&self, token: &str) {
            self.fcm_unregistered
                .lock()
                .unwrap()
                .push(token.to_string());
        }
        pub fn fcm_sent_messages(&self) -> Vec<Value> {
            self.fcm_sent.lock().unwrap().clone()
        }

        /// method は "GET"・"PATCH"・"DELETE" のどれか。次の 1 回だけ 503 を返す。
        pub fn fail_once(&self, method: &'static str, col: &str, id: Option<&str>) {
            self.fail_once_with(method, col, id, StatusCode::SERVICE_UNAVAILABLE);
        }

        /// fail_once と同じだが、返す状態の番号を選べる（例えば、並行する削除に先を越された 404）。
        pub fn fail_once_with(
            &self,
            method: &'static str,
            col: &str,
            id: Option<&str>,
            status: StatusCode,
        ) {
            self.failures.lock().unwrap().push((
                method,
                col.to_string(),
                id.map(str::to_string),
                status,
                0,
            ));
        }

        /// fail_once と同じだが、合う要求を skip 回は通し、その次の 1 回だけ 503 を返す。
        pub fn fail_after(&self, skip: usize, method: &'static str, col: &str, id: Option<&str>) {
            self.failures.lock().unwrap().push((
                method,
                col.to_string(),
                id.map(str::to_string),
                StatusCode::SERVICE_UNAVAILABLE,
                skip,
            ));
        }

        fn take_failure(&self, method: &str, col: &str, id: &str) -> Option<StatusCode> {
            let mut f = self.failures.lock().unwrap();
            let k = f.iter().position(|(m, c, i, _, _)| {
                *m == method && c == col && i.as_deref().is_none_or(|i| i == id)
            })?;
            if f[k].4 > 0 {
                f[k].4 -= 1;
                return None;
            }
            Some(f.remove(k).3)
        }
    }

    impl FakeState {
        /// (method, col, id) の次の要求を止める門を置く。返す (reached, release) の reached は要求が届いたら鳴り、
        /// release を鳴らすと要求が進む（その後に fail_once の注入があれば、それが効く）。
        pub fn gate(
            &self,
            method: &'static str,
            col: &str,
            id: &str,
        ) -> (Arc<tokio::sync::Notify>, Arc<tokio::sync::Notify>) {
            let gate = (
                Arc::new(tokio::sync::Notify::new()),
                Arc::new(tokio::sync::Notify::new()),
            );
            self.gates
                .lock()
                .unwrap()
                .insert((method, col.to_string(), id.to_string()), gate.clone());
            gate
        }

        async fn pass_gate(&self, method: &'static str, col: &str, id: &str) {
            let gate =
                self.gates
                    .lock()
                    .unwrap()
                    .remove(&(method, col.to_string(), id.to_string()));
            if let Some((reached, release)) = gate {
                reached.notify_one();
                release.notified().await;
            }
        }
    }

    fn version_str(v: u64) -> String {
        format!("v{v}")
    }

    #[derive(serde::Deserialize, Default)]
    struct Precondition {
        #[serde(rename = "currentDocument.updateTime")]
        update_time: Option<String>,
        #[serde(rename = "currentDocument.exists")]
        exists: Option<String>,
        /// 部分更新で書くフィールド（updateMask.fieldPaths は繰り返せるので、生の query から拾う）。
        #[serde(skip)]
        update_mask: Vec<String>,
    }

    impl Precondition {
        fn parse(raw: Option<&str>) -> Self {
            let mut pre = Precondition::default();
            let pairs: Vec<(String, String)> =
                serde_urlencoded::from_str(raw.unwrap_or("")).unwrap_or_default();
            for (k, v) in pairs {
                match k.as_str() {
                    "currentDocument.updateTime" => pre.update_time = Some(v),
                    "currentDocument.exists" => pre.exists = Some(v),
                    "updateMask.fieldPaths" => pre.update_mask.push(v),
                    _ => {}
                }
            }
            pre
        }
    }

    async fn get_doc(
        State(st): State<Arc<FakeState>>,
        Path((_project, col, id)): Path<(String, String, String)>,
    ) -> Response {
        st.pass_gate("GET", &col, &id).await;
        if let Some(status) = st.take_failure("GET", &col, &id) {
            return status.into_response();
        }
        // 無い文書を引いても 1 読みと数える（Google の頁は無い文書について書いていないので、多い側に倒す）。
        st.count(Op::Read, &col, 1);
        let docs = st.docs.lock().unwrap();
        match docs.get(&(col, id)) {
            Some(d) => {
                Json(json!({ "fields": d.fields, "updateTime": version_str(d.update_time) }))
                    .into_response()
            }
            None => StatusCode::NOT_FOUND.into_response(),
        }
    }

    async fn patch_doc(
        State(st): State<Arc<FakeState>>,
        Path((_project, col, id)): Path<(String, String, String)>,
        axum::extract::RawQuery(raw): axum::extract::RawQuery,
        Json(body): Json<Value>,
    ) -> Response {
        let pre = Precondition::parse(raw.as_deref());
        st.pass_gate("PATCH", &col, &id).await;
        if let Some(status) = st.take_failure("PATCH", &col, &id) {
            return status.into_response();
        }
        // 前提条件で断られた書き込みも 1 書きと数える（多い側に倒す）。
        st.count(Op::Write, &col, 1);
        let mut docs = st.docs.lock().unwrap();
        let key = (col, id);
        if let Some(want) = &pre.exists {
            let want_exists = want == "true";
            if docs.contains_key(&key) != want_exists {
                return if want_exists {
                    fs_error(StatusCode::NOT_FOUND, "NOT_FOUND")
                } else {
                    fs_error(StatusCode::CONFLICT, "ALREADY_EXISTS")
                };
            }
        }
        if let Some(want_ut) = &pre.update_time {
            match docs.get(&key) {
                Some(d) if version_str(d.update_time) == *want_ut => {}
                _ => return fs_error(StatusCode::BAD_REQUEST, "FAILED_PRECONDITION"),
            }
        }
        let fields = body.get("fields").cloned().unwrap_or_else(|| json!({}));
        let v = st.next();
        // updateMask 指定時は、既存ドキュメントの他フィールドを残したまま該当フィールドだけ
        // 差し替える(部分更新)。指定が無ければ従来通り全体置換。
        let merged = if !pre.update_mask.is_empty() {
            let mut base = docs
                .get(&key)
                .map(|d| d.fields.clone())
                .unwrap_or_else(|| json!({}));
            if let Some(obj) = base.as_object_mut() {
                for field in &pre.update_mask {
                    match fields.get(field) {
                        Some(v) => obj.insert(field.clone(), v.clone()),
                        None => obj.remove(field),
                    };
                }
            }
            base
        } else {
            fields
        };
        docs.insert(
            key,
            Doc {
                fields: merged.clone(),
                update_time: v,
            },
        );
        Json(json!({ "fields": merged, "updateTime": version_str(v) })).into_response()
    }

    /// 実 Firestore と同じ形の誤りの本文。
    fn fs_error(code: StatusCode, status: &str) -> Response {
        (
            code,
            Json(json!({ "error": { "code": code.as_u16(), "status": status } })),
        )
            .into_response()
    }

    async fn delete_doc(
        State(st): State<Arc<FakeState>>,
        Path((_project, col, id)): Path<(String, String, String)>,
        Query(pre): Query<Precondition>,
    ) -> Response {
        st.pass_gate("DELETE", &col, &id).await;
        if let Some(status) = st.take_failure("DELETE", &col, &id) {
            return status.into_response();
        }
        // 無い文書・前提条件で断られた消しも 1 消しと数える（多い側に倒す）。
        st.count(Op::Delete, &col, 1);
        let mut docs = st.docs.lock().unwrap();
        let key = (col, id);
        if let Some(want_ut) = &pre.update_time {
            match docs.get(&key) {
                Some(d) if version_str(d.update_time) == *want_ut => {}
                _ => return fs_error(StatusCode::BAD_REQUEST, "FAILED_PRECONDITION"),
            }
        }
        docs.remove(&key);
        StatusCode::OK.into_response()
    }

    /// fcm.rs::send() が叩く `POST /v1/projects/{project}/messages:send` を模す。
    /// 実際に外部へは送らず、message body を記録して 200 を返すだけ。
    async fn fcm_send(State(st): State<Arc<FakeState>>, Json(body): Json<Value>) -> Response {
        let token = body["message"]["token"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if st.fcm_unregistered.lock().unwrap().contains(&token) {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": { "status": "NOT_FOUND", "details": [{ "errorCode": "UNREGISTERED" }] } })),
            )
                .into_response();
        }
        st.fcm_sent.lock().unwrap().push(body);
        Json(json!({ "name": "projects/fake/messages/1" })).into_response()
    }

    /// `Firestore::query_eq` / `list_recent_ordered` が叩く `POST .../documents:runQuery` を模す。
    /// 単一の fieldFilter(EQUAL, stringValue)、および orderBy(1件)+limit の組み合わせのみ
    /// サポート（実装側が送るのはこの2パターンだけ）。
    async fn run_query(
        State(st): State<Arc<FakeState>>,
        Path(_project): Path<String>,
        Json(body): Json<Value>,
    ) -> Response {
        let sq = &body["structuredQuery"];
        let col = sq["from"][0]["collectionId"]
            .as_str()
            .unwrap_or("")
            .to_string();
        // 失敗を入れるときのメソッド名は "QUERY"（id は無いので None で合わせる）。
        if let Some(status) = st.take_failure("QUERY", &col, "") {
            return status.into_response();
        }
        let docs = st.docs.lock().unwrap();

        let mut matching: Vec<(&(String, String), &Doc)> =
            docs.iter().filter(|((c, _id), _)| *c == col).collect();

        if let Some(filter) = sq.get("where") {
            let field = filter["fieldFilter"]["field"]["fieldPath"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let want = filter["fieldFilter"]["value"]["stringValue"]
                .as_str()
                .unwrap_or("")
                .to_string();
            matching.retain(|(_, d)| {
                d.fields
                    .get(&field)
                    .and_then(|v| v.get("stringValue"))
                    .and_then(|v| v.as_str())
                    == Some(want.as_str())
            });
        }

        if let Some(order_list) = sq.get("orderBy").and_then(|v| v.as_array()) {
            let orders: Vec<(String, bool)> = order_list
                .iter()
                .map(|o| {
                    (
                        o["field"]["fieldPath"].as_str().unwrap_or("").to_string(),
                        o["direction"].as_str() == Some("DESCENDING"),
                    )
                })
                .collect();
            // 複数 orderBy を先頭から順に比較し、同点のときだけ次のキーへ進む
            // (list_recent_ordered が送る __name__ タイブレークを再現するため)。
            matching.sort_by(|a, b| {
                for (field, desc) in &orders {
                    let ord = if field == "__name__" {
                        (a.0.1).cmp(&b.0.1)
                    } else {
                        field_sort_key(&a.1.fields, field).cmp(&field_sort_key(&b.1.fields, field))
                    };
                    let ord = if *desc { ord.reverse() } else { ord };
                    if ord != std::cmp::Ordering::Equal {
                        return ord;
                    }
                }
                std::cmp::Ordering::Equal
            });
        }

        if let Some(limit) = sq.get("limit").and_then(|v| v.as_u64()) {
            matching.truncate(limit as usize);
        }
        // query は返した文書ごとに 1 読み、0 件でも 1 読み。
        st.count(Op::Read, &col, matching.len().max(1));

        let rows: Vec<Value> = matching
            .iter()
            .map(|((c, id), d)| {
                json!({ "document": { "name": format!("projects/fake/databases/(default)/documents/{c}/{id}"), "fields": d.fields } })
            })
            .collect();
        Json(rows).into_response()
    }

    /// orderBy 用の並べ替えキー(文字列)。timestampValue(RFC3339、辞書順で時刻順に一致)を
    /// 優先し、無ければ stringValue にフォールバックする（audit_log の `at` フィールド用途で
    /// 十分。他の型のソートは今のところ不要）。
    fn field_sort_key(fields: &Value, field: &str) -> String {
        let v = match fields.get(field) {
            Some(v) => v,
            None => return String::new(),
        };
        v.get("timestampValue")
            .and_then(|x| x.as_str())
            .or_else(|| v.get("stringValue").and_then(|x| x.as_str()))
            .unwrap_or("")
            .to_string()
    }

    #[derive(serde::Deserialize, Default)]
    struct ListQuery {
        #[serde(rename = "pageSize")]
        page_size: Option<usize>,
        #[serde(rename = "pageToken")]
        page_token: Option<String>,
    }

    /// `Firestore::list_collection` が叩く `GET .../documents/{col}` を模す。
    /// pageToken は「消費済み件数」を文字列化しただけの単純なオフセットで、実 Firestore の
    /// 不透明トークンとは形が違うが、list_collection 側は中身を解釈せずそのまま次のリクエスト
    /// へ渡すだけなので、ページング動作(複数ページに渡って全件取得できるか)を検証するには
    /// これで十分。
    async fn list_docs(
        State(st): State<Arc<FakeState>>,
        Path((_project, col)): Path<(String, String)>,
        Query(q): Query<ListQuery>,
    ) -> Response {
        let docs = st.docs.lock().unwrap();
        let mut matching: Vec<(&(String, String), &Doc)> =
            docs.iter().filter(|((c, _id), _)| *c == col).collect();
        // ページングが安定するよう、id で決定的な順序にする(実Firestoreの順序保証はないが、
        // fakeでは「複数ページに渡って全件・重複無く返ってくるか」の検証を再現可能にするため)。
        matching.sort_by(|a, b| a.0.1.cmp(&b.0.1));

        let page_size = q.page_size.unwrap_or(300).max(1);
        let offset: usize = q
            .page_token
            .as_deref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let page: Vec<_> = matching.into_iter().skip(offset).take(page_size).collect();
        let consumed = offset + page.len();
        // 一覧も query と同じく、頁ごとに返した文書の数（0 件でも 1）を読みと数える。
        st.count(Op::Read, &col, page.len().max(1));

        let documents: Vec<Value> = page
            .iter()
            .map(|((c, id), d)| {
                json!({
                    "name": format!("projects/fake/databases/(default)/documents/{c}/{id}"),
                    "fields": d.fields,
                    "updateTime": version_str(d.update_time),
                })
            })
            .collect();

        let total = docs.iter().filter(|((c, _id), _)| *c == col).count();
        let mut resp = json!({ "documents": documents });
        if consumed < total {
            resp["nextPageToken"] = json!(consumed.to_string());
        }
        Json(resp).into_response()
    }

    /// ランダムな空きポートで起動し `(host:port, 状態ハンドル)` を返す。プロセス終了まで
    /// 生き続ける（テストプロセス全体で共有されるわけではなく、テストごとに専用サーバを1つ立てる）。
    pub async fn spawn() -> (String, Arc<FakeState>) {
        let state = Arc::new(FakeState::default());
        let app = Router::new()
            .route(
                "/v1/projects/{project}/databases/(default)/documents/{col}/{id}",
                get(get_doc).patch(patch_doc).delete(delete_doc),
            )
            .route("/v1/projects/{project}/messages:send", post(fcm_send))
            .route(
                "/v1/projects/{project}/databases/(default)/documents:runQuery",
                post(run_query),
            )
            .route(
                "/v1/projects/{project}/databases/(default)/documents/{col}",
                get(list_docs),
            )
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        (format!("127.0.0.1:{}", addr.port()), state)
    }
}

#[allow(clippy::mixed_attributes_style)]
#[cfg(test)]
mod tests {
    #![cfg(feature = "gcp")]
    use super::*;
    use std::assert_matches;

    /// NF-5: PITR で戻すときは、写しの database の名を FIRESTORE_DATABASE_ID に入れて向け替える。
    /// 入れた名はそのまま使い、未設定と空だけを (default) にする。
    #[test]
    fn resolve_database_falls_back_on_missing_or_empty() {
        assert_eq!(
            resolve_database(Err(std::env::VarError::NotPresent)),
            "(default)"
        );
        assert_eq!(resolve_database(Ok(String::new())), "(default)");
        assert_eq!(resolve_database(Ok("staging".into())), "staging");
    }

    #[test]
    fn base_url_defaults_to_real_firestore_without_emulator() {
        let real = Firestore::build("proj".into(), "(default)".into(), None);
        assert_eq!(real.base_url(), "https://firestore.googleapis.com");
        assert!(real.emulator_host.is_none());
    }

    #[test]
    fn base_url_switches_to_emulator_host() {
        // new_for_test はプロセス全体のグローバル状態(環境変数)を触らないので、
        // 他の並行実行テストと競合しない。
        let emu = Firestore::new_for_test("proj", "127.0.0.1:8180");
        assert_eq!(emu.base_url(), "http://127.0.0.1:8180");
    }

    #[tokio::test]
    async fn emulator_token_is_dummy_and_skips_metadata_server() {
        let fs = Firestore::new_for_test("proj", "127.0.0.1:8180");
        // metadata サーバ(http://metadata.google.internal)へは到達不能な環境でも
        // エミュレータ経路なら即座に固定トークンが返る(到達を試みていないことの間接証拠)。
        let tok = fs.token().await.unwrap();
        assert_eq!(tok, "owner");
    }

    /// 実際に `firebase emulators:start --only firestore` を起動した状態で
    /// `FIRESTORE_EMULATOR_HOST=127.0.0.1:<port> cargo test -- --ignored` で実行する。
    /// 通常の `cargo test` では走らない（エミュレータ常駐を前提にしないため）。
    #[tokio::test]
    #[ignore]
    async fn emulator_roundtrip_set_get_delete() {
        let host = std::env::var("FIRESTORE_EMULATOR_HOST")
            .expect("set FIRESTORE_EMULATOR_HOST to run this test, e.g. 127.0.0.1:8180");
        let _ = host;
        let fs = Firestore::new("test-emu-probe");
        fs.set_doc("probeCol", "doc1", json!({ "hello": s("world") }))
            .await
            .unwrap();
        let got = fs.get_doc("probeCol", "doc1").await.unwrap().unwrap();
        assert_eq!(field_str(&got, "hello"), Some("world"));
        fs.delete_doc("probeCol", "doc1").await.unwrap();
        assert!(fs.get_doc("probeCol", "doc1").await.unwrap().is_none());
    }

    // ドキュメント URL に埋まる ID（accounts/profiles では email = PII）が送受信エラーの
    // ログ文字列へ漏れないことを固定する。without_url を {e} に戻すと落ちる回帰ロック。
    #[tokio::test]
    async fn transport_error_strips_url_with_pii_id() {
        // 閉じたポート(127.0.0.1:1)への接続失敗で URL 付きの reqwest エラーを得る（ネットワーク非依存）。
        let err = crate::http::client()
            .get("http://127.0.0.1:1/v1/documents/accounts/a%40b.com")
            .send()
            .await
            .unwrap_err();
        // 前提の確認: 素の Display は URL（= percent-encode した email）を含む。
        assert!(
            format!("{err}").contains("a%40b.com"),
            "precondition: raw error leaks the id"
        );
        // without_url 後は email を一切含まない（%40 も生 @ も）。
        let scrubbed = format!("get: {}", err.without_url());
        assert!(
            !scrubbed.contains("a%40b.com"),
            "scrubbed leaked %40 form: {scrubbed}"
        );
        assert!(
            !scrubbed.contains("a@b.com"),
            "scrubbed leaked raw form: {scrubbed}"
        );
    }

    /// 上の試験は reqwest の関数をじかに呼ぶ。こちらは get_doc を通し、返す誤りの文に文書 ID が残らないことを見る。
    #[tokio::test]
    async fn get_doc_transport_error_does_not_carry_the_document_id() {
        let fs = Firestore::new_for_test("proj", "127.0.0.1:1");
        let err = fs.get_doc("accounts", "a@b.com").await.unwrap_err();
        assert!(!err.contains("a%40b.com"), "誤りの文に ID が残った: {err}");
        assert!(!err.contains("a@b.com"), "誤りの文に ID が残った: {err}");
    }

    async fn fake() -> Firestore {
        let (host, _state) = fake_firestore::spawn().await;
        Firestore::new_for_test("proj", host)
    }

    crate::document_store_contract::document_store_contract_tests!(fake);

    /// 本文に競合の status が無い 400（不正な要求など）は、競合に負けたのではなく誤りとして返す。
    /// 負けにすると、たとえば長すぎる jti が「リプレイ」になり、原因がログに出ない。
    #[tokio::test]
    async fn a_rejected_request_is_an_error_not_a_lost_race() {
        let (host, state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        state.fail_once_with(
            "PATCH",
            "col",
            Some("id9"),
            axum::http::StatusCode::BAD_REQUEST,
        );
        assert!(fs.create_if_absent("col", "id9", json!({})).await.is_err());
        fs.set_doc("col", "id9", json!({})).await.unwrap();
        state.fail_once_with(
            "PATCH",
            "col",
            Some("id9"),
            axum::http::StatusCode::BAD_REQUEST,
        );
        let (_, ut) = fs
            .get_doc_with_update_time("col", "id9")
            .await
            .unwrap()
            .unwrap();
        assert!(
            fs.set_doc_if_unchanged("col", "id9", json!({}), &ut)
                .await
                .is_err()
        );
        state.fail_once_with(
            "DELETE",
            "col",
            Some("id9"),
            axum::http::StatusCode::BAD_REQUEST,
        );
        assert!(fs.delete_doc_if_unchanged("col", "id9", &ut).await.is_err());
    }

    #[tokio::test]
    async fn list_collection_returns_all_docs_across_multiple_pages() {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        // PAGE_SIZE(100)を超える件数を作り、nextPageTokenによる複数回ループが実際に
        // 発生した上で、過不足も重複もなく全件返ることを検証する。
        const N: usize = 130;
        for i in 0..N {
            fs.set_doc(
                "things",
                &format!("id-{i:03}"),
                json!({ "n": int(i as u64) }),
            )
            .await
            .unwrap();
        }
        // 無関係のコレクションは含まれないことも確認する。
        fs.set_doc("other", "x", json!({})).await.unwrap();

        let rows = fs.list_collection("things").await.unwrap();
        assert_eq!(rows.len(), N);
        let mut ids: Vec<&str> = rows.iter().map(|(id, _, _)| id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), N, "重複が無いこと");
        let want: Vec<String> = (0..N).map(|i| format!("id-{i:03}")).collect();
        assert_eq!(
            rows.iter()
                .map(|(id, _, _)| id.clone())
                .collect::<std::collections::BTreeSet<_>>(),
            want.into_iter().collect::<std::collections::BTreeSet<_>>(),
        );
        for (_, fields, update_time) in &rows {
            assert!(fields.get("n").is_some());
            assert!(!update_time.is_empty());
        }
    }

    /// 応答が返らない要求は、HTTP の時間の上限で誤りとして返る（呼び出しが止まり続けない）。
    #[tokio::test]
    async fn a_request_that_never_answers_times_out() {
        let (host, state) = fake_firestore::spawn().await;
        let fs = Firestore::new_for_test("proj", host);
        let (_reached, _release) = state.gate("GET", "refreshTokens", "HANG");
        let r = tokio::time::timeout(HTTP_TIMEOUT * 3, fs.get_doc("refreshTokens", "HANG")).await;
        assert_matches!(r, Ok(Err(_)), "時間の上限で誤りにならなかった");
    }
}
