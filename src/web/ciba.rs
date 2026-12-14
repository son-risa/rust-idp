use super::*;

/// 承認の口に access token で来てよいのは、`ciba:approve` の scope を持つ token だけ。
/// その scope は登録で許された client しか受けられない（[`crate::model::Client::forbidden_scope`]）。
/// 発行の後に登録から外された client の token も、ここで今の登録を見て断る。
/// RP が利用者の token を持っていても、その利用者宛ての他の RP の要求の一覧・拒否、passkey の credential ID、
/// 通知先の登録には触れさせない。
const APPROVE_SCOPE: &str = "ciba:approve";

async fn approver_token(
    p: &Provider,
    headers: &HeaderMap,
    method: &str,
    path_suffix: &str,
) -> Result<crate::model::AccessToken, Response> {
    let at = authenticate_token(p, headers, method, path_suffix, None).await?;
    let has_scope = at.scope.split_whitespace().any(|s| s == APPROVE_SCOPE);
    let still_allowed = has_scope
        && p.resolve_client(&at.client_id)
            .await
            .is_some_and(|c| c.forbidden_scope(APPROVE_SCOPE).is_none());
    if !still_allowed {
        tracing::warn!(event = "ciba_foreign_client_rejected", path = path_suffix);
        return Err((StatusCode::FORBIDDEN, "forbidden").into_response());
    }
    Ok(at)
}

/// 全部の端末からのログアウトの時刻以前に作られた Pending の要求を、拒否として閉じ、残りを返す。
/// そうした要求は承認されても token の口で断られる（grants.rs の ensure_account_active）。一覧に出すと利用者が
/// 無駄に承認し、dedup で返すと RP は期限まで同じ要求を待ち続ける。閉じると RP の poll には access_denied が届き、
/// RP が要求し直せば新しい要求になる。履歴には利用者の拒否と同じく denied と残す（履歴の状態は 3 つに留める）。
/// ログアウトの時刻を読めなければ誤り（読めない時刻は断る側に倒す。registration::signed_out_before）。
async fn close_requests_from_before_signing_out(
    p: &Provider,
    account_id: &str,
    pending: Vec<crate::ciba::BackchannelAuthRequest>,
) -> Result<Vec<crate::ciba::BackchannelAuthRequest>, String> {
    let Some(fs) = p.docs.as_deref() else {
        return Ok(pending);
    };
    if pending.is_empty() {
        return Ok(pending);
    }
    let before = crate::registration::signed_out_before_of(fs, account_id).await?;
    let mut kept = Vec::with_capacity(pending.len());
    for req in pending {
        if !crate::registration::signed_out_since(req.requested_at(), before) {
            kept.push(req);
            continue;
        }
        // 一覧を読んだ後に期限が過ぎた要求は閉じず、掃除（sweep_expired）に expired として任せる。
        // 拒否の口と同じく、期限の過ぎた要求を denied で確定させない。
        if req.expired() {
            continue;
        }
        let closed = p
            .ciba
            .transition_if_pending(req.auth_req_id.as_str(), crate::ciba::CibaStatus::Denied)
            .await?;
        if closed {
            let entry = crate::ciba::CibaHistoryEntry::from_request(&req, "denied", now_secs());
            let _ = p.ciba.record_history(&entry).await;
        }
    }
    Ok(kept)
}

/// プロフィール画面のポーリング用: 自分宛の pending CIBA 依頼一覧（access token 認証）。
pub(super) async fn ciba_pending_list(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
) -> Response {
    let at = match approver_token(&p, &headers, "GET", "/ciba/pending").await {
        Ok(at) => at,
        Err(r) => return r,
    };
    // 読み取り時スイープ: 期限切れ pending を履歴(expired)へ移して掃除する（掃除漏れ対策）。
    let _ = p.ciba.sweep_expired(&at.account_id).await;
    let pending = p
        .ciba
        .list_pending(&at.account_id)
        .await
        .unwrap_or_default();
    let pending = match close_requests_from_before_signing_out(&p, &at.account_id, pending).await {
        Ok(kept) => kept,
        Err(e) => {
            tracing::error!("ciba_pending_list: close requests from before signing out: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    // 残りは秒で返す。アプリは端末の時計でなく受け取った時刻から数えるので、時計がずれていても残りを取り違えない。
    let now = now_secs();
    let items: Vec<serde_json::Value> = pending
        .iter()
        .map(|r| {
            // authorization_details は JSON 配列文字列を保持しているので、解析して構造のまま返す。
            // 解析失敗（または無し）なら null。承認アプリ（amate）はいま authorization_details を読まず、binding_message だけを見せる。
            let ad: Option<serde_json::Value> = r
                .authorization_details
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            serde_json::json!({
                "auth_req_id": r.auth_req_id.as_str(),
                "client_id": r.client_id,
                "scope": r.scope,
                "binding_message": r.binding_message,
                "authorization_details": ad,
                "expires_in": r.expires_at.saturating_sub(now),
            })
        })
        .collect();
    Json(items).into_response()
}

/// 自分宛の解決済み CIBA 履歴（承認/拒否/期限切れ）。access token 認証。新しい順・最大50件。
pub(super) async fn ciba_history(State(p): State<Arc<Provider>>, headers: HeaderMap) -> Response {
    let at = match approver_token(&p, &headers, "GET", "/ciba/history").await {
        Ok(at) => at,
        Err(r) => return r,
    };
    // 履歴取得のついでに期限切れ pending を expired として履歴へ確定させる。
    let _ = p.ciba.sweep_expired(&at.account_id).await;
    let entries = p
        .ciba
        .list_history(&at.account_id, 50)
        .await
        .unwrap_or_default();
    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| {
            let ad: Option<serde_json::Value> = e
                .authorization_details
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            serde_json::json!({
                "auth_req_id": e.auth_req_id,
                "client_id": e.client_id,
                "scope": e.scope,
                "binding_message": e.binding_message,
                "authorization_details": ad,
                "outcome": e.outcome,
                "resolved_at": e.resolved_at,
            })
        })
        .collect();
    Json(items).into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct FcmTokenReq {
    token: String,
    platform: Option<String>,
}

/// ネイティブアプリの FCM token を登録（access token 認証）。CIBA 通知の宛先になる。
pub(super) async fn fcm_token_register(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Json(req): Json<FcmTokenReq>,
) -> Response {
    let at = match approver_token(&p, &headers, "POST", "/ciba/fcm-tokens").await {
        Ok(at) => at,
        Err(r) => return r,
    };
    let fs = match p.docs.as_deref() {
        Some(f) => f,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    match crate::fcm::save_token(
        fs,
        &at.account_id,
        &req.token,
        req.platform.as_deref().unwrap_or("ios"),
    )
    .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            tracing::error!("fcm save_token: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct FcmTokenDeleteReq {
    token: String,
}

/// サインアウトした端末の FCM token を外す（access token 認証）。その利用者の token のときだけ消す。
/// 登録の有無を漏らさないよう、知らない token・他の利用者の token でも 204 を返す。
pub(super) async fn fcm_token_delete(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Json(req): Json<FcmTokenDeleteReq>,
) -> Response {
    let at = match approver_token(&p, &headers, "DELETE", "/ciba/fcm-tokens").await {
        Ok(at) => at,
        Err(r) => return r,
    };
    let fs = match p.docs.as_deref() {
        Some(f) => f,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    match crate::fcm::delete_token(fs, &at.account_id, &req.token).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            tracing::error!("fcm delete_token: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

const CIBA_GRANT: &str = "urn:openid:params:grant-type:ciba";

/// バックチャネル認証要求（Consumption Device が叩く）。
pub(super) async fn backchannel_auth(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(f) => f,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    let client = match authenticate_client(&p, &headers, &form).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !client.allows_grant(CIBA_GRANT) {
        return OAuthError::UnauthorizedClient("ciba grant not allowed".into()).into_response();
    }
    // JAR (FAPI-CIBA): signed request object を検証し以後のパラメータをその claims から取る。
    // private_key_jwt クライアントは signed request 必須（FAPI-CIBA）。
    let form = match form.get("request").cloned() {
        Some(req) => {
            match crate::request_object::verify(&client, &req, &p.issuer, &p.jar_jti).await {
                Ok(m) => m,
                Err(e) => return e.into_response(),
            }
        }
        None => {
            if client.token_endpoint_auth_method == "private_key_jwt" {
                return OAuthError::InvalidRequest(
                    "signed request object required for this client".into(),
                )
                .into_response();
            }
            form
        }
    };
    // FAPI-CIBA: hint は login_hint / id_token_hint / login_hint_token のうち厳密に 1 つ。
    let hint_count = ["login_hint", "id_token_hint", "login_hint_token"]
        .iter()
        .filter(|k| form.contains_key(**k))
        .count();
    if hint_count != 1 {
        return OAuthError::InvalidRequest(
            "exactly one of login_hint/id_token_hint/login_hint_token is required".into(),
        )
        .into_response();
    }
    let login_hint = match form.get("login_hint") {
        Some(s) => s.trim().to_lowercase(),
        None => return OAuthError::InvalidRequest("login_hint required".into()).into_response(),
    };
    let scope = form
        .get("scope")
        .cloned()
        .unwrap_or_else(|| "openid".into());
    if !scope.split_whitespace().any(|s| s == "openid") {
        return OAuthError::InvalidScope("openid scope required".into()).into_response();
    }
    if let Some(s) = client.forbidden_scope(&scope) {
        return OAuthError::InvalidScope(format!("{s} is not allowed for this client"))
            .into_response();
    }
    let binding = form.get("binding_message").cloned().unwrap_or_default();
    // RFC 9396 authorization_details: 任意。JSON 配列で各要素に type 必須。
    // 4KB / 5 entry の cap を入れて DoS と乱用を抑える。中身の意味は OP は判定せず
    // 受け取って access token に紐付ける（gateway 側の MandatePolicy で照合する）。
    let authorization_details = match form.get("authorization_details") {
        Some(raw) => {
            if raw.len() > 4096 {
                return OAuthError::InvalidRequest("authorization_details too large".into())
                    .into_response();
            }
            let v: serde_json::Value = match serde_json::from_str(raw) {
                Ok(v) => v,
                Err(_) => {
                    return OAuthError::InvalidRequest("authorization_details must be JSON".into())
                        .into_response();
                }
            };
            let arr = match v.as_array() {
                Some(a) => a,
                None => {
                    return OAuthError::InvalidRequest(
                        "authorization_details must be a JSON array".into(),
                    )
                    .into_response();
                }
            };
            if arr.is_empty() || arr.len() > 5 {
                return OAuthError::InvalidRequest(
                    "authorization_details must have 1..=5 entries".into(),
                )
                .into_response();
            }
            for e in arr {
                if e.get("type").and_then(|t| t.as_str()).is_none() {
                    return OAuthError::InvalidRequest(
                        "authorization_details entry requires 'type'".into(),
                    )
                    .into_response();
                }
            }
            Some(raw.clone())
        }
        None => None,
    };
    // login_hint は passkey 登録済みアカウントであること（未登録は即拒否）。
    // account_id は以後、CIBA 要求本体・発行トークンの sub・FCM 宛先解決すべてに使う
    // （login_hint = email は RP 起点のヒントとしてレート制限のキーにのみ残す）。
    // disabled なアカウントは unknown と同じ扱いにする(別分岐にしない): 凍結先へ push を
    // 送って pending 要求を作る無駄を避けつつ、認証済みRPへも「unknown」以上の情報は返さない。
    // passkey が 0 本のアカウントも unknown と同じ（承認できる人がいない）。
    let account = match crate::registration::get_account(fs, &login_hint).await {
        Ok(Some(a)) if !a.account_id.is_empty() && !a.disabled => a,
        Ok(_) => return OAuthError::InvalidRequest("unknown user_id".into()).into_response(),
        Err(e) => {
            tracing::error!("get_account: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    let account_id = match crate::registration::list_credentials(fs, &account).await {
        Ok(c) if !c.is_empty() => account.account_id,
        Ok(_) => return OAuthError::InvalidRequest("unknown user_id".into()).into_response(),
        Err(e) => {
            tracing::error!("list_credentials: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    // dedup: 同 (client_id, account) に未解決の pending があれば、新規発行も push もせず
    // 既存の auth_req_id を返す（冪等）。連発時の端末スパム抑止。要求は account_id で保存しているので、探すのも account_id。
    // 全部の端末からのログアウトより前の要求は token を出せないので返さず、閉じてから新しく作る。
    // 同じ組の Pending が 2 件以上ある（同時の要求で作られうる）ときも、古いものを 1 件ずつ残さないよう、組の Pending を全部渡す。
    let existing = match p.ciba.list_pending(&account_id).await {
        Ok(all) => {
            let mine = all
                .into_iter()
                .filter(|r| r.client_id == client.client_id)
                .collect();
            close_requests_from_before_signing_out(&p, &account_id, mine)
                .await
                .map(|kept| kept.into_iter().next())
        }
        Err(e) => Err(e),
    };
    match existing {
        Ok(Some(existing)) => {
            let remaining = existing.expires_at.saturating_sub(now_secs());
            return (
                [(header::CACHE_CONTROL, "no-store")],
                Json(serde_json::json!({
                    "auth_req_id": existing.auth_req_id.0,
                    "expires_in": remaining,
                    "interval": 2,
                })),
            )
                .into_response();
        }
        Ok(None) => {}
        Err(e) => {
            tracing::error!("ciba dedup: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    // レート制限: dedup を抜けた要求の連発（例: 拒否直後の再試行）を抑止。
    match p
        .ciba_rate
        .check_and_record(fs, &client.client_id, &login_hint)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                [
                    (header::CACHE_CONTROL, "no-store"),
                    (header::RETRY_AFTER, "60"),
                ],
                Json(serde_json::json!({
                    "error": "slow_down",
                    "error_description": "rate limit exceeded for this client/user",
                })),
            )
                .into_response();
        }
        Err(e) => {
            tracing::error!("ciba rate limit: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    match p
        .ciba
        .create(
            &client.client_id,
            &account_id,
            &scope,
            &binding,
            authorization_details.as_deref(),
        )
        .await
    {
        Ok(id) => {
            // FCM で iPhone に承認要求を通知（Cloud Run suspend を避けるため await）。
            // token 未登録/送信失敗でも Web 承認は可能なのでベストエフォート。
            // fcm::save_token は at.account_id（UUID）で保存するため、宛先解決も account_id で行う。
            #[cfg(feature = "gcp")]
            if let Some(fcm) = &p.fcm {
                let _ =
                    crate::fcm::send_ciba_request(fcm, &account_id, &client.client_id, id.as_str())
                        .await;
            }
            (
                [(header::CACHE_CONTROL, "no-store")],
                Json(serde_json::json!({ "auth_req_id": id.0, "expires_in": 300, "interval": 2 })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("ciba create: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 承認 UI: ログイン済セッションが自分宛の pending 要求を承認/拒否する。
/// script の setInterval: 新着の承認依頼を自動表示（FCM の代わりのポーリング）。承認/拒否操作中は止める。
/// session が無い・承認の口が 401（sign-in required）のときは、サインインし直す案内（sign_in_again）を出す。
pub(super) async fn ciba_pending(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let account = match session_account(&p, &jar).await {
        Ok(Some(a)) => a,
        Err(e) => {
            tracing::error!("ciba_pending: get_session: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
        Ok(None) => {
            return Html(localize(
                &format!(
                    "<!doctype html><html lang=\"__LANG__\"><meta charset=\"utf-8\"><p>{}</p>",
                    sign_in_again(&p)
                ),
                lang,
            ))
            .into_response();
        }
    };
    let pending = p.ciba.list_pending(&account).await.unwrap_or_default();
    let pending = match close_requests_from_before_signing_out(&p, &account, pending).await {
        Ok(kept) => kept,
        Err(e) => {
            tracing::error!("ciba_pending: close requests from before signing out: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;")
    };
    let rows: String = pending
        .iter()
        .map(|r| {
            format!(
                "<div class=row><div><b>{}</b><br><small>scope: {}</small></div>\
<button onclick=\"approve('{}')\">[[Approve (passkey)]]</button> \
<button class=rej onclick=\"reject('{}')\">[[Reject]]</button></div>",
                esc(if r.binding_message.is_empty() {
                    "[[(no message)]]"
                } else {
                    &r.binding_message
                }),
                esc(&r.scope),
                esc(r.auth_req_id.as_str()),
                esc(r.auth_req_id.as_str()),
            )
        })
        .collect();
    let body = r##"<!doctype html><html lang="__LANG__"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>[[CIBA approval]]</title>
<style>body{font-family:-apple-system,sans-serif;max-width:480px;margin:32px auto;padding:0 16px}
.row{border:1px solid #ddd;border-radius:8px;padding:12px;margin:12px 0}
button{padding:8px 14px;font-size:15px;background:#3367d6;color:#fff;border:0;border-radius:6px;margin-top:8px}
button.rej{background:#999}#msg{color:#c00}</style></head><body>
<h1>[[CIBA approval]]</h1>
<div id="msg"></div>
<p id="signin" hidden>__SIGN_IN_AGAIN__</p>
__ROWS__
<script>
__WEBAUTHN_JS__
__SERVER_ERROR_JS__
const B="__BASE__";
async function approve(id){
 const msg=document.getElementById('msg');msg.textContent='';window.__busy=true;
 try{
  const r=await fetch(B+'/ciba/'+id+'/passkey-options',{method:'POST',headers:{'content-type':'application/json'},body:'{}'});
  if(r.status===401){signInAgain();return;}
  if(!r.ok){msg.textContent=await errorText(r);window.__busy=false;return;}
  const o=await r.json();
  const cred=await navigator.credentials.get({publicKey:{challenge:b64ToBuf(o.challenge),rpId:o.rpId,timeout:o.timeout,userVerification:'required',allowCredentials:(o.allowCredentials||[]).map(c=>({type:'public-key',id:b64ToBuf(c.id),transports:c.transports}))}});
  const body={id:cred.id,response:{clientDataJSON:bufToB64(cred.response.clientDataJSON),authenticatorData:bufToB64(cred.response.authenticatorData),signature:bufToB64(cred.response.signature)}};
  const v=await fetch(B+'/ciba/'+id+'/approve',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});
  if(v.status===401&&(await v.clone().text())==='sign-in required'){signInAgain();return;}
  if(!v.ok){msg.textContent=await errorText(v);window.__busy=false;return;}
  location.reload();
 }catch(e){msg.textContent=passkeyErrorText(e);window.__busy=false;}
}
function signInAgain(){document.getElementById('signin').hidden=false;}
async function reject(id){
 window.__busy=true;
 await fetch(B+'/ciba/'+id+'/reject',{method:'POST'});
 location.reload();
}
setInterval(()=>{if(!window.__busy)location.reload();},4000);
</script></body></html>"##;
    let rows = if rows.is_empty() {
        "<p>[[There are no pending requests.]]</p>".to_string()
    } else {
        rows
    };
    Html(
        localize(
            &body
                .replace("__SERVER_ERROR_JS__", SERVER_ERROR_JS)
                .replace("__SIGN_IN_AGAIN__", &sign_in_again(&p)),
            lang,
        )
        .replace("__WEBAUTHN_JS__", WEBAUTHN_JS)
        .replace("__BASE__", &p.base_path)
        .replace("__ROWS__", &localize(&rows, lang)),
    )
    .into_response()
}

/// サインインし直す案内。サインインの後は demo_callback が `?next=ciba` の印を見てこの画面へ戻す。
/// 戻り先は印で決め、URL は持ち回らない（admin の require_admin と同じ形）。
fn sign_in_again(p: &Provider) -> String {
    format!(
        "[[Please sign in again to approve.]] <a href=\"{}?next=ciba\">[[Sign in]]</a>",
        super::admin::sign_in_page(p)
    )
}

/// reject と passkey-options を呼べるのは、その要求の宛先の利用者だけ。auth_req_id は path に載ってログに残るので、
/// 知っているだけでは足りないようにする。名乗り方は approve の呼び手に合わせて 2 つ。
/// - ブラウザ（`/ciba` の画面）: cookie（sid）。`__Host-sid` は兄弟のサブドメインからの POST にも付くので、
///   管理画面の門と同じく自分の origin から来た要求に限る。
/// - アプリ（承認インボックス）: `/ciba/pending` と同じ access token（`ciba:approve` の scope を持つものだけ）。
///
/// 無い要求と他人の要求は、どちらも 404 にして見分けさせない。期限切れは呼び手が扱う。
async fn own_request(
    p: &Provider,
    headers: &HeaderMap,
    jar: &CookieJar,
    auth_req_id: &str,
    action: &str,
) -> Result<crate::ciba::BackchannelAuthRequest, Response> {
    let account = if headers.contains_key(header::AUTHORIZATION) {
        approver_token(p, headers, "POST", &format!("/ciba/{auth_req_id}/{action}"))
            .await?
            .account_id
    } else {
        match session_account(p, jar).await {
            Ok(Some(a)) if from_own_origin(headers, &p.origin()) => a,
            Ok(Some(_)) => {
                tracing::warn!(event = "ciba_cross_origin_rejected", action);
                return Err((StatusCode::FORBIDDEN, "forbidden").into_response());
            }
            Ok(None) => {
                return Err((StatusCode::UNAUTHORIZED, "sign-in required").into_response());
            }
            Err(e) => {
                tracing::error!("ciba {action}: get_session: {e}");
                return Err((StatusCode::INTERNAL_SERVER_ERROR, "error").into_response());
            }
        }
    };
    // Firestore が文書 ID として断る形を引くと 400 が返り、ただの「無い」が 500 になる。
    if !crate::ciba::AuthReqId::well_formed(auth_req_id) {
        return Err((StatusCode::NOT_FOUND, "request not found").into_response());
    }
    match p.ciba.get(auth_req_id).await {
        Ok(Some(r)) if r.account == account => Ok(r),
        Ok(_) => Err((StatusCode::NOT_FOUND, "request not found").into_response()),
        Err(e) => {
            tracing::error!("ciba get: {e}");
            Err((StatusCode::INTERNAL_SERVER_ERROR, "error").into_response())
        }
    }
}

pub(super) async fn ciba_approve_options(
    State(p): State<Arc<Provider>>,
    Path(auth_req_id): Path<String>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(f) => f,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    // 承認主体は CIBA 要求の account（account_id/UUID）から決まる。approve 自体はログイン不要で、
    // パスキー assertion（UV 必須）が本人性を証明する。ここは credential ID の一覧を返し challenge を保存するので、
    // 宛先の利用者が名乗った要求だけを受ける（own_request）。
    // passkey の資格情報は accounts/{email} 側にあるため、account_id → email を逆引きしてから引く。
    let req = match own_request(&p, &headers, &jar, &auth_req_id, "passkey-options").await {
        Ok(r) if !r.expired() => r,
        Ok(_) => return (StatusCode::NOT_FOUND, "request not found").into_response(),
        Err(r) => return r,
    };
    let email = match crate::registration::find_email_by_account_id(fs, &req.account).await {
        Ok(Some(e)) => e,
        _ => return (StatusCode::BAD_REQUEST, "no passkey").into_response(),
    };
    let creds = match crate::registration::get_account(fs, &email).await {
        Ok(Some(a)) => crate::registration::list_credentials(fs, &a)
            .await
            .unwrap_or_default(),
        _ => vec![],
    };
    if creds.is_empty() {
        return (StatusCode::BAD_REQUEST, "no passkey").into_response();
    }
    let allow: Vec<_> = creds
        .iter()
        .map(|c| serde_json::json!({ "type": "public-key", "id": c.credential_id, "transports": ["internal", "hybrid"] }))
        .collect();
    let challenge = match crate::registration::create_webauthn_challenge(
        fs,
        &email,
        crate::registration::ChallengeKind::CibaApprove,
        &auth_req_id,
        "",
    )
    .await
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("create challenge: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    Json(serde_json::json!({
        "challenge": challenge,
        "rpId": p.rp_id(),
        "timeout": 60000,
        "userVerification": "required",
        "allowCredentials": allow,
    }))
    .into_response()
}

pub(super) async fn ciba_approve(
    State(p): State<Arc<Provider>>,
    Path(auth_req_id): Path<String>,
    Json(req): Json<AuthVerifyReq>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(f) => f,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    // 承認はログイン不要。チャレンジに紐づくユーザー（passkey-options で発行時に束縛）
    // と CIBA 要求の account が一致し、そのユーザーの登録鍵で assertion を検証する。
    let challenge = match crate::webauthn::extract_challenge(&req.response.client_data_json) {
        Some(c) => c,
        None => return (StatusCode::BAD_REQUEST, "no challenge").into_response(),
    };
    let ((email, kind, uid, _), issued_at) =
        match crate::registration::consume_webauthn_challenge_issued(fs, &challenge).await {
            Ok(Some(t)) => t,
            _ => return (StatusCode::BAD_REQUEST, "challenge invalid/expired").into_response(),
        };
    if kind != crate::registration::ChallengeKind::CibaApprove || uid != auth_req_id {
        return (StatusCode::BAD_REQUEST, "challenge context mismatch").into_response();
    }
    // チャレンジ発行時に束縛されたユーザー（email）= 承認主体。CIBA 要求側は account_id(UUID)
    // で管理しているため、email → account_id に変換してから照合する。
    let account = match crate::registration::get_account(fs, &email).await {
        Ok(Some(a)) if !a.account_id.is_empty() => a,
        _ => return (StatusCode::BAD_REQUEST, "no passkey").into_response(),
    };
    let ciba_req = match p.ciba.get(&auth_req_id).await {
        Ok(Some(r)) if r.account == account.account_id && !r.expired() => r,
        _ => return (StatusCode::NOT_FOUND, "request not found").into_response(),
    };
    let cred = match crate::registration::find_credential(fs, &account, &req.id).await {
        Ok(Some(c)) => c,
        Ok(None) => return (StatusCode::BAD_REQUEST, "credential id mismatch").into_response(),
        Err(e) => {
            tracing::error!("find_credential: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    match crate::webauthn::verify_authentication(
        &req.response.client_data_json,
        &req.response.authenticator_data,
        &req.response.signature,
        &challenge,
        &p.origin(),
        &p.rp_id(),
        &cred.pub_x,
        &cred.pub_y,
        cred.sign_count,
        true, // CIBA 承認は UV(生体/PIN) 必須
    ) {
        Ok(n) => {
            if let Err(e) = crate::registration::record_use(fs, &account, &cred, n).await {
                tracing::warn!(event = "passkey_use_not_recorded", "{e}");
            }
        }
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                format!("passkey verify failed: {e}"),
            )
                .into_response();
        }
    }
    // approve は session を見ないので、全部の端末からのログアウトより前に passkey-options で出した challenge は
    // ここで断る（passkey-options の名乗りが通る門と同じ時刻と比べる）。disabled と同じく署名の検証の後に置き、
    // challenge だけを持つ第三者に「全部の端末からログアウトした」ことを判別させない。
    match crate::registration::signed_out_before_of(fs, &account.account_id).await {
        Ok(before) if crate::registration::signed_out_since(issued_at, before) => {
            return (StatusCode::UNAUTHORIZED, "sign-in required").into_response();
        }
        Ok(_) => {}
        Err(e) => {
            tracing::error!("ciba approve: signed_out_before: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    // disabled チェックは署名検証の後: login.rs と同じ理由で、実 passkey を持たない
    // 第三者に凍結状態を判別させるオラクルにしないため、正規の所有者だと確認できてから
    // 初めて拒否理由を返す。
    if account.disabled {
        tracing::warn!(event = "ciba_approve_blocked_disabled", sub = %super::pseudonymize_sub(&account.account_id));
        return (StatusCode::FORBIDDEN, "account disabled").into_response();
    }
    let _ = ciba_req; // 検証済み。承認に進む。
    // 先勝ち: Pending のときだけ Approved へ原子的に遷移。既に承認/拒否済みなら 409。
    match p
        .ciba
        .transition_if_pending(&auth_req_id, crate::ciba::CibaStatus::Approved)
        .await
    {
        Ok(true) => {
            // 監査履歴に「承認」を追記（ベストエフォート。失敗しても承認は成立させる）。
            let entry =
                crate::ciba::CibaHistoryEntry::from_request(&ciba_req, "approved", now_secs());
            let _ = p.ciba.record_history(&entry).await;
        }
        Ok(false) => return (StatusCode::CONFLICT, "already handled").into_response(),
        Err(e) => {
            tracing::error!("transition: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

pub(super) async fn ciba_reject(
    State(p): State<Arc<Provider>>,
    Path(auth_req_id): Path<String>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    // 拒否は宛先の利用者だけができる（own_request）。auth_req_id を知る第三者が拒否すると、RP に
    // access_denied が届き、履歴にも denied と残る。passkey は要らない（拒否は安全な側に倒れる操作）。
    // 先勝ち: Pending のときだけ Denied へ。履歴記録のため要求を読んでおく。
    let req = match own_request(&p, &headers, &jar, &auth_req_id, "reject").await {
        Ok(r) => r,
        Err(r) => return r,
    };
    // 期限切れは「拒否」で確定させない（denied と誤記録しない）。スイープが expired として
    // 履歴に確定する。クライアントが UI を区別できるよう 409（偽の成功 204 を返さない）。
    if req.expired() {
        return (StatusCode::CONFLICT, "expired").into_response();
    }
    match p
        .ciba
        .transition_if_pending(&auth_req_id, crate::ciba::CibaStatus::Denied)
        .await
    {
        // 拒否成立。
        Ok(true) => {
            let entry = crate::ciba::CibaHistoryEntry::from_request(&req, "denied", now_secs());
            let _ = p.ciba.record_history(&entry).await;
            StatusCode::NO_CONTENT.into_response()
        }
        // 既に承認/拒否済み。偽成功にせず 409 で区別させる。
        Ok(false) => (StatusCode::CONFLICT, "already handled").into_response(),
        Err(e) => {
            tracing::error!("transition: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

#[cfg(all(test, feature = "gcp"))]
mod tests {
    use super::*;
    use crate::ciba::{CibaStatus, CibaStore, MemoryCibaStore};
    use crate::fido::verify::test_support::*;
    use crate::firestore::fake_firestore;
    use crate::registration::ChallengeKind;
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::{Signature, SigningKey};
    use p256::elliptic_curve::Generate;

    const EMAIL: &str = "user@example.com";
    const ACCOUNT: &str = "acct-1";
    const CRED: &str = "cred-1";

    async fn seeded(owner: &SigningKey) -> (Arc<Provider>, Arc<MemoryCibaStore>, String) {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let (x, y) = ec_xy(owner);
        let reg = crate::webauthn::RegOutcome {
            credential_id: CRED.into(),
            pub_x: crate::webauthn::b64e(&x),
            pub_y: crate::webauthn::b64e(&y),
            sign_count: 0,
            aaguid: String::new(),
        };
        crate::registration::save_credential(&*fs, EMAIL, ACCOUNT, &reg)
            .await
            .unwrap();
        let ciba = Arc::new(MemoryCibaStore::default());
        let id = ciba
            .create("rp", ACCOUNT, "openid", "pay 100", None)
            .await
            .unwrap();
        let p = Provider::new("https://idp.example")
            .with_firestore(fs)
            .with_ciba(ciba.clone())
            .with_client(app_client(APPROVER, Some("ciba:approve")))
            .with_client(app_client(PLAIN_APP, None));
        (Arc::new(p), ciba, id.0)
    }

    /// 登録で `ciba:approve` を許された client と、許されていない client。
    const APPROVER: &str = "approver-app";
    const PLAIN_APP: &str = "plain-app";

    fn app_client(id: &str, scope: Option<&str>) -> crate::model::Client {
        crate::model::Client {
            client_id: id.into(),
            redirect_uris: vec![],
            token_endpoint_auth_method: "none".into(),
            client_secret: None,
            grant_types: vec!["authorization_code".into()],
            post_logout_redirect_uris: vec![],
            initiate_login_uri: None,
            dpop_bound: false,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: false,
            id_token_signed_response_alg: None,
            scope: scope.map(Into::into),
        }
    }

    async fn approve_with(p: &Arc<Provider>, auth_req_id: &str, signer: &SigningKey) -> StatusCode {
        approve_with_challenge_for(p, auth_req_id, auth_req_id, signer).await
    }

    async fn approve_with_challenge_for(
        p: &Arc<Provider>,
        auth_req_id: &str,
        challenge_for: &str,
        signer: &SigningKey,
    ) -> StatusCode {
        let fs = p.docs.as_deref().unwrap();
        let challenge = crate::registration::create_webauthn_challenge(
            fs,
            EMAIL,
            ChallengeKind::CibaApprove,
            challenge_for,
            "",
        )
        .await
        .unwrap();
        approve_with_challenge(p, auth_req_id, &challenge, signer).await
    }

    async fn approve_with_challenge(
        p: &Arc<Provider>,
        auth_req_id: &str,
        challenge: &str,
        signer: &SigningKey,
    ) -> StatusCode {
        let auth_data = build_auth_data(&p.rp_id(), 0x01 | 0x04, 1, None);
        let cdj = client_data_json("webauthn.get", challenge, &p.origin());
        let mut signed = auth_data.clone();
        signed.extend_from_slice(&Sha256::digest(&cdj));
        let sig: Signature = signer.sign(&signed);
        let req: AuthVerifyReq = serde_json::from_value(serde_json::json!({
            "id": CRED,
            "response": {
                "clientDataJSON": crate::webauthn::b64e(&cdj),
                "authenticatorData": crate::webauthn::b64e(&auth_data),
                "signature": crate::webauthn::b64e(sig.to_der().as_bytes()),
            },
        }))
        .unwrap();
        ciba_approve(State(p.clone()), Path(auth_req_id.to_string()), Json(req))
            .await
            .status()
    }

    #[tokio::test]
    async fn approval_needs_the_users_passkey() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;

        let attacker = SigningKey::generate();
        assert_eq!(
            approve_with(&p, &id, &attacker).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );

        assert_eq!(approve_with(&p, &id, &owner).await, StatusCode::OK);
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Approved
        );
    }

    #[tokio::test]
    async fn a_challenge_issued_for_another_request_cannot_approve_this_one() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let other = ciba
            .create("rp", ACCOUNT, "openid", "pay 9999", None)
            .await
            .unwrap();

        assert_eq!(
            approve_with_challenge_for(&p, &id, other.as_str(), &owner).await,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    /// ブラウザの名乗り: sid の cookie と、自分の origin の Origin。
    async fn browser_of(
        p: &Provider,
        account: &str,
        origin: Option<&str>,
    ) -> (HeaderMap, CookieJar) {
        let sid = format!("sid-{account}");
        p.store
            .save_session(Session {
                sid: sid.clone(),
                account_id: account.into(),
                auth_time: 0,
            })
            .await
            .unwrap();
        let mut c = HeaderMap::new();
        c.insert(
            header::COOKIE,
            format!("{SID_COOKIE}={sid}").parse().unwrap(),
        );
        let mut h = HeaderMap::new();
        if let Some(o) = origin {
            h.insert(header::ORIGIN, o.parse().unwrap());
        }
        (h, CookieJar::from_headers(&c))
    }

    /// アプリの名乗り: access token（Bearer）。
    async fn app_of(p: &Provider, account: &str) -> (HeaderMap, CookieJar) {
        token_with(p, account, APPROVER, "openid ciba:approve").await
    }

    async fn token_with(
        p: &Provider,
        account: &str,
        client: &str,
        scope: &str,
    ) -> (HeaderMap, CookieJar) {
        let token = format!("at-{client}-{account}-{}", scope.replace(' ', "_"));
        p.store
            .save_access_token(crate::model::AccessToken {
                token: token.clone(),
                client_id: client.into(),
                account_id: account.into(),
                scope: scope.into(),
                jkt: None,
                aud: None,
                acr: None,
                auth_time: None,
                authorization_details: None,
                mandate_consumed: false,
            })
            .await
            .unwrap();
        let mut h = HeaderMap::new();
        h.insert(
            header::AUTHORIZATION,
            format!("Bearer {token}").parse().unwrap(),
        );
        (h, CookieJar::default())
    }

    async fn reject_as(p: &Arc<Provider>, id: &str, who: (HeaderMap, CookieJar)) -> StatusCode {
        ciba_reject(State(p.clone()), Path(id.to_string()), who.0, who.1)
            .await
            .status()
    }

    async fn options_as(p: &Arc<Provider>, id: &str, who: (HeaderMap, CookieJar)) -> Response {
        ciba_approve_options(State(p.clone()), Path(id.to_string()), who.0, who.1).await
    }

    /// auth_req_id を知っているだけでは拒否できない。宛先の利用者が、ブラウザ（自分の origin）かアプリで名乗ったときだけ。
    #[tokio::test]
    async fn only_the_addressed_user_can_reject() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let pending =
            || async { ciba.get(&id).await.unwrap().unwrap().status == CibaStatus::Pending };

        assert_eq!(
            reject_as(&p, &id, (HeaderMap::new(), CookieJar::default())).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            reject_as(
                &p,
                &id,
                browser_of(&p, "acct-2", Some("https://idp.example")).await
            )
            .await,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            reject_as(&p, &id, app_of(&p, "acct-2").await).await,
            StatusCode::NOT_FOUND
        );
        for origin in [Some("https://evil.idp.example"), Some("null"), None] {
            assert_eq!(
                reject_as(&p, &id, browser_of(&p, ACCOUNT, origin).await).await,
                StatusCode::FORBIDDEN,
                "{origin:?}"
            );
        }
        let mut bad = app_of(&p, ACCOUNT).await;
        bad.0
            .insert(header::AUTHORIZATION, "Bearer nope".parse().unwrap());
        assert_eq!(reject_as(&p, &id, bad).await, StatusCode::UNAUTHORIZED);
        assert!(pending().await);
        assert_eq!(
            reject_as(&p, "no-such-id", app_of(&p, ACCOUNT).await).await,
            StatusCode::NOT_FOUND
        );

        assert_eq!(
            reject_as(&p, &id, app_of(&p, ACCOUNT).await).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Denied
        );
        assert_eq!(
            reject_as(&p, &id, app_of(&p, ACCOUNT).await).await,
            StatusCode::CONFLICT
        );

        let other = ciba
            .create("rp", ACCOUNT, "openid", "pay 1", None)
            .await
            .unwrap();
        assert_eq!(
            reject_as(
                &p,
                other.as_str(),
                browser_of(&p, ACCOUNT, Some("https://idp.example")).await
            )
            .await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            ciba.get(other.as_str()).await.unwrap().unwrap().status,
            CibaStatus::Denied
        );
    }

    /// 全部の端末からログアウトした時刻以前のブラウザの session では、承認（passkey の options）も拒否もできない。
    /// 名乗りを session_account で引くので、ログアウトの時刻を見る門を通る。
    #[tokio::test]
    async fn a_browser_session_from_before_signing_out_everywhere_cannot_approve_or_reject() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let browser = || browser_of(&p, ACCOUNT, Some("https://idp.example"));
        assert_eq!(
            options_as(&p, &id, browser().await).await.status(),
            StatusCode::OK
        );

        crate::registration::mark_signed_out(p.docs.as_deref().unwrap(), EMAIL)
            .await
            .unwrap();
        assert_eq!(
            options_as(&p, &id, browser().await).await.status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            reject_as(&p, &id, browser().await).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    /// approve は session を見ない。全部の端末からログアウトする前に passkey-options で得た challenge は、
    /// 本人の passkey の署名が付いていても承認に使えない。
    #[tokio::test]
    async fn a_challenge_issued_before_signing_out_everywhere_cannot_approve() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let options = options_as(
            &p,
            &id,
            browser_of(&p, ACCOUNT, Some("https://idp.example")).await,
        )
        .await;
        assert_eq!(options.status(), StatusCode::OK);
        let body = axum::body::to_bytes(options.into_body(), usize::MAX)
            .await
            .unwrap();
        let options: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let challenge = options["challenge"].as_str().unwrap().to_string();

        crate::registration::mark_signed_out(p.docs.as_deref().unwrap(), EMAIL)
            .await
            .unwrap();
        assert_eq!(
            approve_with_challenge(&p, &id, &challenge, &owner).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    /// auth_time にサインインした session で passkey-options を頼み、出た challenge を返す。
    async fn challenge_from_options(p: &Arc<Provider>, id: &str, auth_time: u64) -> String {
        let (h, _) = browser_of(p, ACCOUNT, Some("https://idp.example")).await;
        let sid = "sid-later";
        p.store
            .save_session(Session {
                sid: sid.into(),
                account_id: ACCOUNT.into(),
                auth_time,
            })
            .await
            .unwrap();
        let mut c = HeaderMap::new();
        c.insert(
            header::COOKIE,
            format!("{SID_COOKIE}={sid}").parse().unwrap(),
        );
        let options = options_as(p, id, (h, CookieJar::from_headers(&c))).await;
        assert_eq!(options.status(), StatusCode::OK);
        let body = axum::body::to_bytes(options.into_body(), usize::MAX)
            .await
            .unwrap();
        let options: serde_json::Value = serde_json::from_slice(&body).unwrap();
        options["challenge"].as_str().unwrap().to_string()
    }

    /// 全部の端末からログアウトした後でも、その後にサインインし直して得た challenge では承認できる。
    #[tokio::test]
    async fn after_signing_out_everywhere_a_challenge_issued_later_can_approve() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let past = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            - 10;
        p.docs
            .as_deref()
            .unwrap()
            .update_field(
                "accounts",
                EMAIL,
                crate::registration::SIGNED_OUT_BEFORE,
                crate::firestore::ts(&crate::firestore::rfc3339(past)),
            )
            .await
            .unwrap();
        let challenge = challenge_from_options(&p, &id, past + 5).await;
        assert_eq!(
            approve_with_challenge(&p, &id, &challenge, &owner).await,
            StatusCode::OK
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Approved
        );
    }

    /// issuedAt を持たない challenge（この欄を足す前に出したもの）は、全部の端末からのログアウトがあれば断る。
    #[tokio::test]
    async fn a_challenge_without_issued_at_cannot_approve_after_signing_out_everywhere() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let challenge = challenge_from_options(&p, &id, 0).await;
        let fs = p.docs.as_deref().unwrap();
        let mut fields = fs
            .take_doc("webauthnChallenges", &challenge)
            .await
            .unwrap()
            .unwrap();
        assert!(fields.as_object_mut().unwrap().remove("issuedAt").is_some());
        fs.set_doc("webauthnChallenges", &challenge, fields)
            .await
            .unwrap();

        crate::registration::mark_signed_out(fs, EMAIL)
            .await
            .unwrap();
        assert_eq!(
            approve_with_challenge(&p, &id, &challenge, &owner).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    /// 全部の端末からのログアウトと同じ秒に出した challenge も断る（境は「以前」）。
    #[tokio::test]
    async fn a_challenge_issued_in_the_same_second_as_signing_out_everywhere_cannot_approve() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let challenge = challenge_from_options(&p, &id, 0).await;
        let fs = p.docs.as_deref().unwrap();
        let issued_at = fs
            .get_doc("webauthnChallenges", &challenge)
            .await
            .unwrap()
            .unwrap()["issuedAt"]
            .clone();
        assert!(issued_at.get("timestampValue").is_some());
        fs.update_field(
            "accounts",
            EMAIL,
            crate::registration::SIGNED_OUT_BEFORE,
            issued_at,
        )
        .await
        .unwrap();
        assert_eq!(
            approve_with_challenge(&p, &id, &challenge, &owner).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    fn now_epoch() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    async fn set_signed_out_before(p: &Provider, at: u64) {
        p.docs
            .as_deref()
            .unwrap()
            .update_field(
                "accounts",
                EMAIL,
                crate::registration::SIGNED_OUT_BEFORE,
                crate::firestore::ts(&crate::firestore::rfc3339(at)),
            )
            .await
            .unwrap();
    }

    /// 全部の端末からのログアウトより前に作った Pending の要求は、アプリの一覧にも承認の画面にも出さず、拒否として閉じる。
    /// 承認しても token の口で断られる要求を、利用者に承認させない。RP の poll には access_denied が届く。
    #[tokio::test]
    async fn a_pending_request_from_before_signing_out_everywhere_is_closed_and_not_listed() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        set_signed_out_before(&p, now_epoch()).await;

        let r = ciba_pending_list(State(p.clone()), app_of(&p, ACCOUNT).await.0).await;
        assert_eq!(r.status(), StatusCode::OK);
        let body = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            list,
            serde_json::json!([]),
            "ログアウト前の要求が一覧に出た"
        );
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Denied
        );
        let history = ciba.list_history(ACCOUNT, 10).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].outcome, "denied");
    }

    /// 承認の画面（ブラウザ）も、ログアウトの後にサインインし直した session で開いたとき、ログアウト前の要求を出さない。
    #[tokio::test]
    async fn the_approval_page_does_not_list_a_request_from_before_signing_out_everywhere() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let now = now_epoch();
        set_signed_out_before(&p, now).await;
        p.store
            .save_session(Session {
                sid: "sid-later".into(),
                account_id: ACCOUNT.into(),
                auth_time: now + 5,
            })
            .await
            .unwrap();
        let mut c = HeaderMap::new();
        c.insert(
            header::COOKIE,
            format!("{SID_COOKIE}=sid-later").parse().unwrap(),
        );
        let r = ciba_pending(
            State(p.clone()),
            HeaderMap::new(),
            CookieJar::from_headers(&c),
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        let text = page_text(r).await;
        assert!(!text.contains(&id), "ログアウト前の要求が承認の画面に出た");
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Denied
        );
    }

    /// 一覧を読んだ後に期限の過ぎた要求は、ログアウトより前のものでも denied で閉じず、Pending のまま掃除に任せる。
    #[tokio::test]
    async fn an_expired_request_from_before_signing_out_is_left_to_the_sweep() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        let now = now_epoch();
        ciba.set_expires_at(&id, now - 1);
        set_signed_out_before(&p, now).await;
        let req = ciba.get(&id).await.unwrap().unwrap();
        assert!(req.expired());

        let kept = close_requests_from_before_signing_out(&p, ACCOUNT, vec![req])
            .await
            .unwrap();
        assert!(kept.is_empty());
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
        assert!(ciba.list_history(ACCOUNT, 10).await.unwrap().is_empty());
    }

    /// ログアウトの後に作られた要求は、そのまま一覧に出し、閉じない。
    #[tokio::test]
    async fn a_request_made_after_signing_out_everywhere_stays_listed() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        set_signed_out_before(&p, now_epoch() - 10).await;

        let r = ciba_pending_list(State(p.clone()), app_of(&p, ACCOUNT).await.0).await;
        assert_eq!(r.status(), StatusCode::OK);
        let body = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(list[0]["auth_req_id"].as_str(), Some(id.as_str()));
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
    }

    /// 承認の口に入れるのは、登録で `ciba:approve` を許された client の、その scope を持つ token だけ。
    /// 利用者の token を持つ RP でも、scope が無い・登録で許されていない・壊れた Authorization なら入れない。
    #[tokio::test]
    async fn only_tokens_with_the_approve_scope_of_an_allowed_client_reach_the_approval_endpoints()
    {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;

        let refused: Vec<(&str, &str)> = vec![
            ("rp", "openid"),
            // 登録の無い client が、何かの道で scope を持った token（登録の前に出たものなど）。
            ("rp", "openid ciba:approve"),
            // 許された client でも、scope の無い token。
            (APPROVER, "openid"),
            // 登録はあるが scope を許されていない client。
            (PLAIN_APP, "openid ciba:approve"),
        ];
        crate::fcm::save_token(p.docs.as_deref().unwrap(), ACCOUNT, "rp-device", "ios")
            .await
            .unwrap();
        for (client, scope) in refused {
            let who = || token_with(&p, ACCOUNT, client, scope);
            let case = format!("{client} / {scope}");
            assert_eq!(
                reject_as(&p, &id, who().await).await,
                StatusCode::FORBIDDEN,
                "{case}"
            );
            assert_eq!(
                options_as(&p, &id, who().await).await.status(),
                StatusCode::FORBIDDEN,
                "{case}"
            );
            assert_eq!(
                ciba_pending_list(State(p.clone()), who().await.0)
                    .await
                    .status(),
                StatusCode::FORBIDDEN,
                "{case}"
            );
            assert_eq!(
                ciba_history(State(p.clone()), who().await.0).await.status(),
                StatusCode::FORBIDDEN,
                "{case}"
            );
            assert_eq!(
                fcm_token_register(
                    State(p.clone()),
                    who().await.0,
                    Json(FcmTokenReq {
                        token: "rp-device".into(),
                        platform: None,
                    }),
                )
                .await
                .status(),
                StatusCode::FORBIDDEN,
                "{case}"
            );
            assert_eq!(
                fcm_token_delete(
                    State(p.clone()),
                    who().await.0,
                    Json(FcmTokenDeleteReq {
                        token: "rp-device".into(),
                    }),
                )
                .await
                .status(),
                StatusCode::FORBIDDEN,
                "{case}"
            );
        }
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["rp-device"]);

        // Authorization が在れば、値が壊れていても cookie の道には落ちない（宛先の利用者の sid を持っていても）。
        for bad in ["Basic cnA6cnA=", "Bearer", "bogus"] {
            let (mut h, jar) = browser_of(&p, ACCOUNT, Some("https://idp.example")).await;
            h.insert(header::AUTHORIZATION, bad.parse().unwrap());
            assert_eq!(
                reject_as(&p, &id, (h, jar)).await,
                StatusCode::UNAUTHORIZED,
                "{bad}"
            );
        }
        assert_eq!(
            ciba.get(&id).await.unwrap().unwrap().status,
            CibaStatus::Pending
        );

        assert_eq!(
            ciba_pending_list(State(p.clone()), app_of(&p, ACCOUNT).await.0)
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            ciba_history(State(p.clone()), app_of(&p, ACCOUNT).await.0)
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            options_as(&p, &id, app_of(&p, ACCOUNT).await)
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            reject_as(&p, &id, app_of(&p, ACCOUNT).await).await,
            StatusCode::NO_CONTENT
        );
    }

    async fn device_tokens(p: &Provider, account: &str) -> Vec<String> {
        let mut t: Vec<String> = p
            .docs
            .as_deref()
            .unwrap()
            .query_eq("fcmDevices", "accountId", account)
            .await
            .unwrap()
            .iter()
            .filter_map(|(_, f)| crate::firestore::field_str(f, "token").map(str::to_string))
            .collect();
        t.sort();
        t
    }

    async fn delete_fcm_as(p: &Arc<Provider>, headers: HeaderMap, token: &str) -> StatusCode {
        fcm_token_delete(
            State(p.clone()),
            headers,
            Json(FcmTokenDeleteReq {
                token: token.into(),
            }),
        )
        .await
        .status()
    }

    /// 消せるのは自分の token だけ。他の利用者の token・知らない token にも 204 を返し、有無を漏らさない。
    #[tokio::test]
    async fn deleting_an_fcm_token_removes_only_the_callers_own() {
        let owner = SigningKey::generate();
        let (p, _ciba, _id) = seeded(&owner).await;
        let fs = p.docs.as_deref().unwrap();
        crate::fcm::save_token(fs, ACCOUNT, "my-phone", "ios")
            .await
            .unwrap();
        crate::fcm::save_token(fs, ACCOUNT, "my-pad", "ios")
            .await
            .unwrap();
        crate::fcm::save_token(fs, "acct-2", "their-phone", "ios")
            .await
            .unwrap();

        let me = || async { app_of(&p, ACCOUNT).await.0 };
        assert_eq!(
            delete_fcm_as(&p, me().await, "my-phone").await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["my-pad"]);

        assert_eq!(
            delete_fcm_as(&p, me().await, "their-phone").await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(device_tokens(&p, "acct-2").await, ["their-phone"]);

        assert_eq!(
            delete_fcm_as(&p, me().await, "never-registered").await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["my-pad"]);
    }

    /// access token の無い求めは、登録の口と同じく 401 で断り、何も消さない。
    #[tokio::test]
    async fn deleting_an_fcm_token_needs_an_access_token() {
        let owner = SigningKey::generate();
        let (p, _ciba, _id) = seeded(&owner).await;
        crate::fcm::save_token(p.docs.as_deref().unwrap(), ACCOUNT, "my-phone", "ios")
            .await
            .unwrap();
        let register = fcm_token_register(
            State(p.clone()),
            HeaderMap::new(),
            Json(FcmTokenReq {
                token: "my-phone".into(),
                platform: None,
            }),
        )
        .await
        .status();
        assert_eq!(register, StatusCode::UNAUTHORIZED);
        assert_eq!(
            delete_fcm_as(&p, HeaderMap::new(), "my-phone").await,
            register
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["my-phone"]);
    }

    /// 文書の保存先が無い配備では、登録の口と同じく 503。
    #[tokio::test]
    async fn deleting_an_fcm_token_without_a_document_store_is_unavailable() {
        let p = Arc::new(
            Provider::new("https://idp.example")
                .with_client(app_client(APPROVER, Some("ciba:approve"))),
        );
        assert_eq!(
            delete_fcm_as(&p, app_of(&p, ACCOUNT).await.0, "my-phone").await,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    /// 端末の置き場を読み書きできないときは 500。消せていないのに 204 を返して、アプリに消えたと思わせない。
    #[tokio::test]
    async fn deleting_an_fcm_token_fails_when_the_device_store_is_down() {
        let p = Arc::new(
            Provider::new("https://idp.example")
                .with_document_store(Arc::new(crate::document_store::FailingDocs::only(
                    "fcmDevices",
                )))
                .with_client(app_client(APPROVER, Some("ciba:approve"))),
        );
        assert_eq!(
            delete_fcm_as(&p, app_of(&p, ACCOUNT).await.0, "my-phone").await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    /// DPoP に束縛した token の DPoP の header。proof の htm は `htm`、htu は口の URL。
    async fn dpop_bound_as(p: &Provider, key: &SigningKey, htm: &str) -> HeaderMap {
        let pt = key.verifying_key().to_sec1_point(false);
        let jkt = crate::es256::jwk_thumbprint_p256(
            &crate::es256::b64url_encode(pt.x().unwrap()),
            &crate::es256::b64url_encode(pt.y().unwrap()),
        );
        let token = format!("at-dpop-{htm}");
        p.store
            .save_access_token(crate::model::AccessToken {
                token: token.clone(),
                client_id: APPROVER.into(),
                account_id: ACCOUNT.into(),
                scope: "openid ciba:approve".into(),
                jkt: Some(jkt),
                aud: None,
                acr: None,
                auth_time: None,
                authorization_details: None,
                mandate_consumed: false,
            })
            .await
            .unwrap();
        let mut claims = crate::dpop_verifier_contract::claims(
            htm,
            &format!("{}/ciba/fcm-tokens", p.issuer),
            now_secs() as i64,
        );
        claims["ath"] = crate::dpop::ath(&token).into();
        let mut h = HeaderMap::new();
        h.insert(
            header::AUTHORIZATION,
            format!("DPoP {token}").parse().unwrap(),
        );
        h.insert(
            "dpop",
            crate::dpop_verifier_contract::proof(key, &claims)
                .parse()
                .unwrap(),
        );
        h
    }

    async fn register_fcm_as(p: &Arc<Provider>, headers: HeaderMap, token: &str) -> StatusCode {
        fcm_token_register(
            State(p.clone()),
            headers,
            Json(FcmTokenReq {
                token: token.into(),
                platform: None,
            }),
        )
        .await
        .status()
    }

    /// DPoP の proof は、口の method で作ったものだけを受ける。登録（POST）の proof で消せず、
    /// 消す（DELETE）の proof で登録できない。
    #[tokio::test]
    async fn fcm_token_endpoints_take_only_a_proof_made_for_their_method() {
        let owner = SigningKey::generate();
        let (p, _ciba, _id) = seeded(&owner).await;
        let key = SigningKey::generate();

        assert_eq!(
            register_fcm_as(&p, dpop_bound_as(&p, &key, "DELETE").await, "my-phone").await,
            StatusCode::UNAUTHORIZED
        );
        assert!(device_tokens(&p, ACCOUNT).await.is_empty());
        assert_eq!(
            register_fcm_as(&p, dpop_bound_as(&p, &key, "POST").await, "my-phone").await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["my-phone"]);

        assert_eq!(
            delete_fcm_as(&p, dpop_bound_as(&p, &key, "POST").await, "my-phone").await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(device_tokens(&p, ACCOUNT).await, ["my-phone"]);
        assert_eq!(
            delete_fcm_as(&p, dpop_bound_as(&p, &key, "DELETE").await, "my-phone").await,
            StatusCode::NO_CONTENT
        );
        assert!(device_tokens(&p, ACCOUNT).await.is_empty());
    }

    /// 一覧は、各求めの期限までの残りの秒数を `expires_in` で返す。
    #[tokio::test]
    async fn pending_list_tells_seconds_left() {
        let owner = SigningKey::generate();
        let (p, ciba, id) = seeded(&owner).await;
        ciba.set_expires_at(&id, now_secs() + 100);
        let r = ciba_pending_list(State(p.clone()), app_of(&p, ACCOUNT).await.0).await;
        assert_eq!(r.status(), StatusCode::OK);
        let body = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        let items: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(items[0]["auth_req_id"], id.as_str());
        let left = items[0]["expires_in"].as_u64().unwrap();
        assert!((99..=100).contains(&left), "{left}");
    }

    /// Firestore が文書 ID として断る形の auth_req_id は、引かずに 404 にする（引けば 400 が 500 になる）。
    #[tokio::test]
    async fn a_malformed_auth_req_id_is_not_found_rather_than_an_error() {
        let (host, state) = fake_firestore::spawn().await;
        let fs = Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let ciba = Arc::new(crate::ciba::FirestoreCibaStore::new(fs.clone()));
        let p = Arc::new(
            Provider::new("https://idp.example")
                .with_firestore(fs)
                .with_ciba(ciba)
                .with_client(app_client(APPROVER, Some("ciba:approve"))),
        );
        let too_long = "a".repeat(200);
        for id in ["__x__", too_long.as_str()] {
            // 引きに行けば、この 400 が返る（実の Firestore が断るときと同じ）。
            state.fail_once_with("GET", "cibaRequests", None, StatusCode::BAD_REQUEST);
            assert_eq!(
                reject_as(&p, id, app_of(&p, ACCOUNT).await).await,
                StatusCode::NOT_FOUND,
                "{id}"
            );
            assert_eq!(
                options_as(&p, id, app_of(&p, ACCOUNT).await).await.status(),
                StatusCode::NOT_FOUND,
                "{id}"
            );
            state.clear_failures();
        }
        // 形の正しい ID なら引きに行き、Firestore の誤りは 500 のまま。上の 404 が引かずに返したものだと示す。
        state.fail_once_with("GET", "cibaRequests", None, StatusCode::BAD_REQUEST);
        assert_eq!(
            reject_as(&p, "no-such-id", app_of(&p, ACCOUNT).await).await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    /// credential ID の一覧と challenge は、宛先の利用者にだけ渡す。approve は今までどおり passkey だけで通る。
    #[tokio::test]
    async fn passkey_options_are_given_only_to_the_addressed_user() {
        let owner = SigningKey::generate();
        let (p, _ciba, id) = seeded(&owner).await;

        assert_eq!(
            options_as(&p, &id, (HeaderMap::new(), CookieJar::default()))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            options_as(&p, &id, app_of(&p, "acct-2").await)
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            options_as(
                &p,
                &id,
                browser_of(&p, ACCOUNT, Some("https://evil.idp.example")).await
            )
            .await
            .status(),
            StatusCode::FORBIDDEN
        );

        for who in [
            app_of(&p, ACCOUNT).await,
            browser_of(&p, ACCOUNT, Some("https://idp.example")).await,
        ] {
            let r = options_as(&p, &id, who).await;
            assert_eq!(r.status(), StatusCode::OK);
            let body = axum::body::to_bytes(r.into_body(), usize::MAX)
                .await
                .unwrap();
            let o: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(o["allowCredentials"][0]["id"], CRED);
        }
        assert_eq!(approve_with(&p, &id, &owner).await, StatusCode::OK);
    }

    async fn page_text(r: Response) -> String {
        let body = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }

    /// session の無い承認の画面は、サインインし直すと承認の画面へ戻る link（`?next=ciba`）を出す。
    /// 戻り先は印の名前だけで、サインインの画面とその後の画面は admin と ciba の印しか受けない（URL を持ち回らない）。
    #[tokio::test]
    async fn the_approval_page_without_a_session_links_to_sign_in_and_back_to_itself() {
        for (base, link) in [("", "/?next=ciba"), ("/oidc", "/oidc?next=ciba")] {
            let p = Arc::new(Provider::new("https://idp.example").with_base_path(base));
            let html = page_text(
                ciba_pending(State(p.clone()), HeaderMap::new(), CookieJar::default()).await,
            )
            .await;
            assert!(
                html.contains("Please sign in again to approve."),
                "{base:?}"
            );
            assert!(html.contains(&format!("<a href=\"{link}\">")), "{base:?}");

            // session がある画面も、承認の口の 401 で同じ案内を出せるよう持っている。
            let (_, jar) = browser_of(&p, ACCOUNT, None).await;
            let html = page_text(ciba_pending(State(p.clone()), HeaderMap::new(), jar).await).await;
            assert!(
                html.contains(&format!(
                    "<p id=\"signin\" hidden>Please sign in again to approve. <a href=\"{link}\">"
                )),
                "{base:?}"
            );
            assert!(html.contains("if(r.status===401){signInAgain();return;}"));
            // 承認の口の 401 は、サインインが要るとき（本文 sign-in required）だけ案内に回す。
            assert!(html.contains(
                "if(v.status===401&&(await v.clone().text())==='sign-in required'){signInAgain();return;}"
            ));
        }

        let p = Arc::new(Provider::new("https://idp.example"));
        let entry = crate::web::pages::demo_start(State(p.clone()), HeaderMap::new())
            .await
            .0;
        assert!(entry.contains(
            "const NEXT=new URLSearchParams(location.search).get('next');if(NEXT==='admin'||NEXT==='ciba')sessionStorage.setItem('next',NEXT);"
        ));
        let back = crate::web::pages::demo_callback(State(p), HeaderMap::new())
            .await
            .0;
        assert!(back.contains(
            "if(next==='admin'||next==='ciba'){sessionStorage.removeItem('next');location.replace(ISSUER+'/'+next);return;}"
        ));
        assert_eq!(back.matches("location.replace(ISSUER+'/'+next)").count(), 1);
    }
}
