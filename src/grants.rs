//! grant_type ごとのハンドラ。node-oidc-provider の `actions/grants/*` 相当。
//! ciba を足す時はこの trait に impl を増やし Provider に登録する。

use crate::ciba::CibaStatus;
use crate::error::OAuthError;
use crate::jws::b64url;
use crate::model::{AccessToken, AuthorizationCode, Client, RefreshToken, TokenResponse};
use crate::provider::Provider;
use crate::store::CodeTake;
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[async_trait]
pub trait GrantHandler: Send + Sync {
    fn grant_type(&self) -> &'static str;
    async fn handle(
        &self,
        p: &Provider,
        client: &Client,
        form: &HashMap<String, String>,
        dpop_jkt: Option<String>,
    ) -> Result<TokenResponse, OAuthError>;
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn opaque() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

fn has_scope(scope: &str, want: &str) -> bool {
    scope.split_whitespace().any(|s| s == want)
}

/// id_token を署名してから access token を保存し、両方を返す。両 grant で共通。
/// 登録 alg に対応する署名鍵が無い場合や署名できない場合はエラーで、access token を保存しない。
#[allow(clippy::too_many_arguments)]
async fn issue_access_and_id(
    p: &Provider,
    client_id: &str,
    account_id: &str,
    scope: &str,
    nonce: Option<&str>,
    auth_time: Option<u64>,
    acr: Option<&str>,
    dpop_jkt: Option<String>,
    id_token_alg: Option<&str>,
    resource: Option<&str>,
    authorization_details: Option<&str>,
) -> Result<(String, String), OAuthError> {
    let access_token = opaque();
    let iat = now();
    let mut claims = serde_json::json!({
        "iss": p.issuer,
        "sub": account_id,
        "aud": client_id,
        "iat": iat,
        "exp": iat + 900,
        // at_hash (OIDC Core 3.1.3.6): ES256 は SHA-256 の左 128bit を base64url。
        "at_hash": at_hash(&access_token),
    });
    if let Some(n) = nonce {
        claims["nonce"] = serde_json::json!(n);
    }
    if let Some(t) = auth_time {
        claims["auth_time"] = serde_json::json!(t);
    }
    if let Some(a) = acr {
        claims["acr"] = serde_json::json!(a);
    }
    // 署名の誤りの文には KMS の応答（鍵の道など）が入りうるので RP には返さない。中身は kms_sign_failed に残る。
    let id_token = p
        .signer_for(id_token_alg)?
        .sign(&claims)
        .await
        .map_err(|_| OAuthError::ServerError("temporarily unavailable".into()))?;

    p.store
        .save_access_token(AccessToken {
            token: access_token.clone(),
            client_id: client_id.to_string(),
            account_id: account_id.to_string(),
            scope: scope.to_string(),
            jkt: dpop_jkt,
            aud: resource.map(str::to_string),
            acr: acr.map(str::to_string),
            auth_time,
            authorization_details: authorization_details.map(str::to_string),
            mandate_consumed: false,
        })
        .await?;
    // 監査イベント（Cloud Logging metric/alert 用）。sub は擬似化して平文 PII をログに残さない。
    tracing::info!(event = "token_issued", client_id = %client_id, sub = %crate::web::pseudonymize_sub(account_id), scope = %scope);
    Ok((access_token, id_token))
}

/// at_hash: access_token の ASCII を SHA-256 し、左半分(128bit=16byte)を base64url。
fn at_hash(access_token: &str) -> String {
    let digest = Sha256::digest(access_token.as_bytes());
    b64url(&digest[..16])
}

/// offline_access scope があればリフレッシュトークンを発行・保存して返す（新規 family を採番）。
/// authorize/CIBA からの初回発行に使う（ローテーションは handle 側で直接行う）。
#[allow(clippy::too_many_arguments)]
async fn maybe_issue_refresh(
    p: &Provider,
    client_id: &str,
    account_id: &str,
    scope: &str,
    resource: Option<&str>,
    acr: Option<&str>,
    auth_time: Option<u64>,
    jkt: Option<&str>,
    is_public: bool,
) -> Result<Option<String>, OAuthError> {
    if !has_scope(scope, "offline_access") {
        return Ok(None);
    }
    // B-5: public client は DPoP 束縛(jkt)が無い限り refresh を発行しない。発行してしまうと
    // client 認証も鍵束縛も無い bearer 長命資格情報になり、#41 で refresh 時に拒否する対象を
    // そもそも作らない（発行時点で塞ぐ）。
    if jkt.is_none() && is_public {
        return Ok(None);
    }
    let token = opaque();
    p.store
        .save_refresh_token(RefreshToken {
            token: token.clone(),
            client_id: client_id.to_string(),
            account_id: account_id.to_string(),
            scope: scope.to_string(),
            resource: resource.map(str::to_string),
            jkt: jkt.map(str::to_string),
            acr: acr.map(str::to_string),
            auth_time,
            family_id: opaque(),
            used: false,
            replaced_by: None,
        })
        .await?;
    Ok(Some(token))
}

/// 保存したが渡さなかったトークンを消す。消せなくても、渡していないので誰も使えない。
async fn discard_unissued(p: &Provider, refresh: Option<&str>, access: Option<&str>) {
    if let Some(t) = refresh
        && let Err(e) = p.store.revoke_refresh_token(t).await
    {
        tracing::warn!(
            event = "unissued_token_not_removed",
            kind = "refresh",
            "{e}"
        );
    }
    if let Some(t) = access
        && let Err(e) = p.store.revoke_access_token(t).await
    {
        tracing::warn!(event = "unissued_token_not_removed", kind = "access", "{e}");
    }
}

pub struct AuthorizationCodeGrant;

/// A3: 凍結したアカウントには、凍結の直前に出たコード・承認済みの CIBA・RT のどこからも発行しない。
/// 凍結の失効（account_admin::revoke_all）はコードと CIBA の要求を消さず、RT の回しと競りうるので、
/// 発行の時にも見る。Firestore を使わない構成（テスト・PoC）には凍結が無いので見ない。
///
/// 全部の端末からログアウトしたアカウント（signedOutBefore を持つ）では、`signed_in_at`（コード・RT の
/// auth_time、CIBA は要求を作った時刻）がその時刻以前なら断る。分からない（None）ものも断る。
/// ログアウトの失効は時刻を書いてから消すので、消している間に回された RT や出たコードもここで止まる。
/// CIBA は承認の時刻を持たないので、要求の時刻と比べる。承認は要求より後なので、比べる時刻は早めに出て
/// 断る側に倒れる（ログアウトの前に作った要求を後で承認しても断り、RP は要求し直す）。
async fn ensure_account_active(
    p: &Provider,
    account_id: &str,
    signed_in_at: Option<u64>,
) -> Result<(), OAuthError> {
    let Some(fs) = p.docs.as_deref() else {
        return Ok(());
    };
    // accountsByUuid の逆引きは書き損ねても登録を通す作りで、消したアカウントでは先に消えるので使わない。
    // accounts を accountId で直に引き、無ければ（消した後も）断る。
    let found = fs
        .query_eq("accounts", "accountId", account_id)
        .await
        .map_err(OAuthError::ServerError)?;
    if found.is_empty()
        || found
            .iter()
            .any(|(_, f)| crate::firestore::field_bool(f, "disabled").unwrap_or(false))
    {
        return Err(OAuthError::InvalidGrant(
            "account is disabled or deleted".into(),
        ));
    }
    let mut signed_out_before = 0;
    for (_, f) in &found {
        signed_out_before = signed_out_before
            .max(crate::registration::signed_out_before(f).map_err(OAuthError::ServerError)?);
    }
    if signed_out_before > 0
        && signed_in_at.is_none_or(|t| crate::registration::signed_out_since(t, signed_out_before))
    {
        return Err(OAuthError::InvalidGrant(
            "signed out on all devices; sign in again".into(),
        ));
    }
    Ok(())
}

/// コードと token 要求の照合。初回の交換と、再利用の失効の前の両方で使う。
fn check_code_request(
    code: &AuthorizationCode,
    client: &Client,
    form: &HashMap<String, String>,
    dpop_jkt: Option<&str>,
) -> Result<(), OAuthError> {
    if code.client_id != client.client_id {
        return Err(OAuthError::InvalidGrant(
            "code issued to another client".into(),
        ));
    }
    if code.expires_at < now() {
        return Err(OAuthError::InvalidGrant(
            "authorization code expired".into(),
        ));
    }

    let redirect_uri = form
        .get("redirect_uri")
        .ok_or_else(|| OAuthError::InvalidRequest("redirect_uri required".into()))?;
    if *redirect_uri != code.redirect_uri {
        return Err(OAuthError::InvalidGrant("redirect_uri mismatch".into()));
    }

    // PKCE 検証 (S256)。
    if let Some(challenge) = &code.code_challenge {
        let verifier = form
            .get("code_verifier")
            .ok_or_else(|| OAuthError::InvalidGrant("code_verifier required".into()))?;
        let computed = b64url(Sha256::digest(verifier.as_bytes()));
        if &computed != challenge {
            return Err(OAuthError::InvalidGrant("PKCE verification failed".into()));
        }
    }

    // DPoP key binding (RFC 9449 §10): PAR/authorize で dpop_jkt 指定時は
    // token の DPoP proof の jkt と一致必須。不一致は invalid_dpop_proof。
    if let Some(want_jkt) = &code.dpop_jkt {
        match dpop_jkt {
            Some(got) if got == want_jkt => {}
            _ => {
                return Err(OAuthError::InvalidDpopProof(
                    "DPoP proof jkt does not match dpop_jkt bound at authorization".into(),
                ));
            }
        }
    }
    Ok(())
}

#[async_trait]
impl GrantHandler for AuthorizationCodeGrant {
    fn grant_type(&self) -> &'static str {
        "authorization_code"
    }

    async fn handle(
        &self,
        p: &Provider,
        client: &Client,
        form: &HashMap<String, String>,
        dpop_jkt: Option<String>,
    ) -> Result<TokenResponse, OAuthError> {
        let code_val = form
            .get("code")
            .ok_or_else(|| OAuthError::InvalidRequest("code required".into()))?;
        let (code, reused) = match p.store.take_code(code_val).await? {
            CodeTake::Fresh(c) => (c, false),
            CodeTake::Reused(c) => (c, true),
            CodeTake::Unknown => {
                return Err(OAuthError::InvalidGrant(
                    "code not found or already used".into(),
                ));
            }
        };
        // 再利用の失効は、client・redirect_uri・PKCE・DPoP がすべて合ってから。漏れたコードだけでは
        // （公開 client は client_id を名乗るだけで通るので）正規の利用者の RT を消せないようにする。
        // 再利用のときは、照合のどの段で落ちたかを文言で明かさない。
        let checked = check_code_request(&code, client, form, dpop_jkt.as_deref());
        if reused && checked.is_err() {
            return Err(OAuthError::InvalidGrant(
                "code not found or already used".into(),
            ));
        }
        checked?;
        if reused {
            p.store.revoke_code_tokens(code_val).await;
            return Err(OAuthError::InvalidGrant(
                "code not found or already used".into(),
            ));
        }
        ensure_account_active(p, &code.account_id, Some(code.auth_time)).await?;

        let token_type = if dpop_jkt.is_some() { "DPoP" } else { "Bearer" };
        let (access_token, id_token) = issue_access_and_id(
            p,
            &client.client_id,
            &code.account_id,
            &code.scope,
            code.nonce.as_deref(),
            Some(code.auth_time),
            code.acr.as_deref(),
            dpop_jkt.clone(),
            client.id_token_signed_response_alg.as_deref(),
            code.resource.as_deref(),
            None,
        )
        .await?;
        // RFC 9449 §5: DPoP proof を伴う発行では refresh token も同じ鍵に束縛する。
        let refresh_token = maybe_issue_refresh(
            p,
            &client.client_id,
            &code.account_id,
            &code.scope,
            code.resource.as_deref(),
            code.acr.as_deref(),
            Some(code.auth_time),
            dpop_jkt.as_deref(),
            client.is_public(),
        )
        .await?;
        // 再利用時に失効させるため、発行トークンをコードに紐付ける。紐付けを書けないまま返すと、
        // コードの再利用を見つけても失効させる相手が分からないので、発行を誤りにする。
        p.store
            .link_issued_tokens(code_val, &access_token, refresh_token.as_deref())
            .await?;
        // 保存の後にもう一度見る。全部の端末からのログアウトが保存と競っても、その失効が見つけて消すか、ここで断る。
        if let Err(e) = ensure_account_active(p, &code.account_id, Some(code.auth_time)).await {
            discard_unissued(p, refresh_token.as_deref(), Some(access_token.as_str())).await;
            return Err(e);
        }

        Ok(TokenResponse {
            access_token,
            token_type: token_type.into(),
            expires_in: 900,
            scope: code.scope,
            id_token: Some(id_token),
            refresh_token,
            authorization_details: None,
        })
    }
}

pub struct RefreshTokenGrant;

#[async_trait]
impl GrantHandler for RefreshTokenGrant {
    fn grant_type(&self) -> &'static str {
        "refresh_token"
    }

    async fn handle(
        &self,
        p: &Provider,
        client: &Client,
        form: &HashMap<String, String>,
        dpop_jkt: Option<String>,
    ) -> Result<TokenResponse, OAuthError> {
        let rt_val = form
            .get("refresh_token")
            .ok_or_else(|| OAuthError::InvalidRequest("refresh_token required".into()))?;

        // 消費前に所有者と DPoP 束縛を検証する。検証失敗で被害者の RT をローテーション消費
        // （=失効）させないため、まず get で参照して通過したものだけ take で単回消費する。
        let pre = p.store.get_refresh_token(rt_val).await?.ok_or_else(|| {
            OAuthError::InvalidGrant("refresh_token not found or already used".into())
        })?;

        if pre.client_id != client.client_id {
            return Err(OAuthError::InvalidGrant(
                "refresh_token issued to another client".into(),
            ));
        }

        // DPoP 束縛 (RFC 9449 §5): 発行時に鍵束縛された RT は、提示 proof の jkt が一致必須。
        // 盗難 RT を攻撃者の鍵へ付け替える攻撃を防ぐ。束縛なしの RT は public client では拒否
        // （client 認証が無く、束縛も無ければ bearer 長命資格情報になってしまうため）。
        match (&pre.jkt, &dpop_jkt) {
            (Some(bound), Some(got)) if bound == got => {}
            (Some(_), _) => {
                return Err(OAuthError::InvalidDpopProof(
                    "DPoP proof jkt does not match the key bound to this refresh token".into(),
                ));
            }
            (None, _) if client.is_public() => {
                return Err(OAuthError::InvalidGrant(
                    "refresh token for a public client must be DPoP-bound".into(),
                ));
            }
            (None, _) => {}
        }

        // 系列の失効の札を見る。familyId を持たない RT（familyId を書く前、2026-06-11 より前に始まった鎖）は
        // 札を置く系列が無いので、ローテーションさせずにログインし直させる。
        if pre.family_id.is_empty() {
            return Err(OAuthError::InvalidGrant(
                "refresh token has no family; sign in again".into(),
            ));
        }
        if p.store.refresh_family_revoked(&pre.family_id).await? {
            return Err(OAuthError::InvalidGrant(
                "refresh token family revoked".into(),
            ));
        }

        // B-4 再利用検知（OAuth Security BCP）: 消費済み(used)の RT が再提示されたら盗難
        // （系列の分岐）とみなし、系列全体を失効してアラートする。delete でなく used マークで
        // 残しているからこそ検知できる（盗難者・正規ユーザ双方が再認証を強いられる）。
        if pre.used {
            tracing::warn!(
                event = "refresh_reuse_detected",
                client_id = %client.client_id,
                family = %pre.family_id,
                sub = %crate::web::pseudonymize_sub(&pre.account_id)
            );
            p.store.revoke_refresh_family(&pre.family_id, rt_val).await;
            return Err(OAuthError::InvalidGrant(
                "refresh token reuse detected; token family revoked".into(),
            ));
        }
        if pre
            .auth_time
            .is_some_and(|t| t.saturating_add(crate::store::REFRESH_ABSOLUTE_MAX_SECS) < now())
        {
            return Err(OAuthError::InvalidGrant(
                "refresh token is past its absolute lifetime; sign in again".into(),
            ));
        }
        ensure_account_active(p, &pre.account_id, pre.auth_time).await?;

        // scope の縮小は許可、拡大は拒否（RFC 6749 §6）。指定なしは元の scope を踏襲。
        let scope = match form.get("scope") {
            Some(req) => {
                let original: Vec<&str> = pre.scope.split_whitespace().collect();
                if req.split_whitespace().all(|s| original.contains(&s)) {
                    req.clone()
                } else {
                    return Err(OAuthError::InvalidScope(
                        "scope must not exceed original".into(),
                    ));
                }
            }
            None => pre.scope.clone(),
        };

        // ローテーション: 新 RT を先に保存してから、old に used=true と replaced_by を CAS で書き、
        // 書き込みの後にもう一度系列の札を見る。失効がこの 2 つの書き込みのどこに割り込んでも、札が書き込みより
        // 先ならここで断り、後なら新 RT は札のある系列に属するので次に出されたときに断る。CAS 敗北（並行/競合）と
        // 札は invalid_grant で、先に保存した新 RT は誰にも渡していないので消す。
        let new_refresh = has_scope(&scope, "offline_access").then(opaque);
        if let Some(new_token) = &new_refresh {
            p.store
                .save_refresh_token(RefreshToken {
                    token: new_token.clone(),
                    client_id: client.client_id.clone(),
                    account_id: pre.account_id.clone(),
                    scope: scope.clone(),
                    resource: pre.resource.clone(),
                    jkt: pre.jkt.clone(),
                    // A2: 前に要求の写しで入った acr を回し続けないよう、引き継がない。
                    acr: None,
                    auth_time: pre.auth_time,
                    family_id: pre.family_id.clone(),
                    used: false,
                    replaced_by: None,
                })
                .await?;
        }
        // AT も古い RT を使用済みにする前に作る。後で作ると、AT の保存の失敗で古い RT だけが使用済みになり、
        // RP が古い RT で試し直したときに再利用として系列ごと失効する。
        let token_type = if dpop_jkt.is_some() { "DPoP" } else { "Bearer" };
        // auth_time は再認証しないので元の RT から引き継ぐ。acr は出さない（A2: 満たしたと言える値が無い）。
        let (access_token, id_token) = match issue_access_and_id(
            p,
            &client.client_id,
            &pre.account_id,
            &scope,
            None,
            pre.auth_time,
            None,
            dpop_jkt,
            client.id_token_signed_response_alg.as_deref(),
            pre.resource.as_deref(),
            None,
        )
        .await
        {
            Ok(x) => x,
            Err(e) => {
                discard_unissued(p, new_refresh.as_deref(), None).await;
                return Err(e);
            }
        };
        let unissued = |p| discard_unissued(p, new_refresh.as_deref(), Some(access_token.as_str()));

        let marked = match p
            .store
            .mark_refresh_used(rt_val, new_refresh.as_deref())
            .await
        {
            Ok(m) => m,
            Err(e) => {
                // 古い RT が使われた印を書けたかどうか分からない。新しいトークンは誰にも渡していないので消し、
                // 5xx を返す。RP は古い RT で試し直せる（書けていれば、そのときは再利用として断られる）。
                unissued(p).await;
                return Err(e.into());
            }
        };
        let revoked = match p.store.refresh_family_revoked(&pre.family_id).await {
            Ok(r) => r,
            Err(e) => {
                // 札を確かめられないまま渡すと、失効した系列にトークンを出しうる。
                unissued(p).await;
                return Err(e.into());
            }
        };
        if !marked || revoked {
            unissued(p).await;
            return Err(OAuthError::InvalidGrant(if marked {
                "refresh token family revoked".into()
            } else {
                "refresh_token not found or already used".into()
            }));
        }
        // 書き込みの後にもう一度見る。全部の端末からのログアウトは時刻を書いてから消すので、ここで時刻が見えなければ、
        // 新しい RT と AT はその失効が探す前に保存されている（失効が消す）。
        if let Err(e) = ensure_account_active(p, &pre.account_id, pre.auth_time).await {
            unissued(p).await;
            return Err(e);
        }
        let refresh_token = new_refresh;

        Ok(TokenResponse {
            access_token,
            token_type: token_type.into(),
            expires_in: 900,
            scope,
            id_token: Some(id_token),
            refresh_token,
            authorization_details: None,
        })
    }
}

/// CIBA poll: auth_req_id をポーリングし、承認済みならトークンを発行する。
pub struct CibaGrant;

#[async_trait]
impl GrantHandler for CibaGrant {
    fn grant_type(&self) -> &'static str {
        "urn:openid:params:grant-type:ciba"
    }

    async fn handle(
        &self,
        p: &Provider,
        client: &Client,
        form: &HashMap<String, String>,
        dpop_jkt: Option<String>,
    ) -> Result<TokenResponse, OAuthError> {
        let auth_req_id = form
            .get("auth_req_id")
            .ok_or_else(|| OAuthError::InvalidRequest("auth_req_id required".into()))?;
        let req = p
            .ciba
            .get(auth_req_id)
            .await
            .map_err(OAuthError::ServerError)?
            .ok_or_else(|| OAuthError::InvalidGrant("unknown auth_req_id".into()))?;

        if req.client_id != client.client_id {
            return Err(OAuthError::InvalidGrant(
                "auth_req_id issued to another client".into(),
            ));
        }
        if req.expired() {
            p.ciba.delete(auth_req_id).await.ok();
            return Err(OAuthError::ExpiredToken("auth_req_id expired".into()));
        }

        // 状態で網羅分岐（Rust の enum match）。
        match req.status {
            CibaStatus::Pending => Err(OAuthError::AuthorizationPending(
                "authorization pending".into(),
            )),
            CibaStatus::Denied => {
                p.ciba.delete(auth_req_id).await.ok();
                Err(OAuthError::AccessDenied(
                    "end-user denied the request".into(),
                ))
            }
            CibaStatus::Approved => {
                // CIBA は単回。Approved→削除を CAS で原子化し、並行 poll での二重発行を防ぐ。
                // 消費に成功した呼び出しだけがトークンを発行できる。
                // 消費の前に見る。ここで読みに失敗して 5xx を返すなら、承認は残り RP が試し直せる（多くの場合。
                // 発行の後の確かめで読みに失敗すると、要求は消費済みで、RP は要求し直す）。
                let requested_at = req.expires_at.saturating_sub(crate::ciba::TTL_SECS);
                ensure_account_active(p, &req.account, Some(requested_at)).await?;
                let req = p
                    .ciba
                    .consume_if_approved(auth_req_id)
                    .await
                    .map_err(OAuthError::ServerError)?
                    .ok_or_else(|| OAuthError::InvalidGrant("auth_req_id already used".into()))?;
                let token_type = if dpop_jkt.is_some() { "DPoP" } else { "Bearer" };
                let (access_token, id_token) = issue_access_and_id(
                    p,
                    &client.client_id,
                    &req.account,
                    &req.scope,
                    None,
                    None,
                    None,
                    dpop_jkt,
                    client.id_token_signed_response_alg.as_deref(),
                    None,
                    req.authorization_details.as_deref(),
                )
                .await?;
                if let Err(e) = ensure_account_active(p, &req.account, Some(requested_at)).await {
                    discard_unissued(p, None, Some(access_token.as_str())).await;
                    return Err(e);
                }
                // 承認時の authorization_details を JSON 配列としてレスポンスへ載せる（RFC 9396）。
                let ad_value = req
                    .authorization_details
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
                Ok(TokenResponse {
                    access_token,
                    token_type: token_type.into(),
                    expires_in: 900,
                    scope: req.scope,
                    id_token: Some(id_token),
                    refresh_token: None,
                    authorization_details: ad_value,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jws::b64url;
    use crate::model::{AuthorizationCode, Client, RefreshToken};
    use crate::provider::Provider;
    use crate::store::Store;
    use sha2::{Digest, Sha256};

    fn provider() -> Provider {
        Provider::new("https://op.example.com")
    }

    fn client(id: &str) -> Client {
        Client {
            client_id: id.into(),
            redirect_uris: vec!["https://rp/cb".into()],
            token_endpoint_auth_method: "none".into(),
            client_secret: None,
            grant_types: vec!["authorization_code".into(), "refresh_token".into()],
            post_logout_redirect_uris: vec![],
            initiate_login_uri: None,
            dpop_bound: false,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: false,
            id_token_signed_response_alg: None,
            scope: None,
        }
    }

    fn base_code(code: &str, client_id: &str) -> AuthorizationCode {
        AuthorizationCode {
            code: code.into(),
            client_id: client_id.into(),
            account_id: "user@example.com".into(),
            redirect_uri: "https://rp/cb".into(),
            scope: "openid".into(),
            nonce: None,
            code_challenge: None,
            code_challenge_method: None,
            auth_time: now(),
            acr: None,
            dpop_jkt: None,
            resource: None,
            expires_at: u64::MAX,
        }
    }

    fn rt(token: &str, client_id: &str, scope: &str) -> RefreshToken {
        RefreshToken {
            token: token.into(),
            client_id: client_id.into(),
            account_id: "user@example.com".into(),
            scope: scope.into(),
            resource: None,
            jkt: None,
            acr: None,
            auth_time: None,
            family_id: "fam-test".into(),
            used: false,
            replaced_by: None,
        }
    }

    /// DPoP 鍵に束縛された refresh token（public client の通常経路）。
    fn rt_bound(token: &str, client_id: &str, scope: &str, jkt: &str) -> RefreshToken {
        RefreshToken {
            jkt: Some(jkt.into()),
            ..rt(token, client_id, scope)
        }
    }

    /// A2: 前に要求の写しで acr が入った RT を回しても、新しい RT・AT に acr を引き継がない。
    #[tokio::test]
    async fn refresh_does_not_carry_over_an_old_acr() {
        let p = provider();
        let c = client("public-app");
        let old = RefreshToken {
            acr: Some("urn:mace:incommon:iap:bronze".into()),
            ..rt_bound("RT0", "public-app", "openid offline_access", "KEY-A")
        };
        p.store.save_refresh_token(old).await.unwrap();
        let r = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", "RT0")]),
                Some("KEY-A".into()),
            )
            .await
            .unwrap();
        let new_rt = p
            .store
            .get_refresh_token(r.refresh_token.as_deref().unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(new_rt.acr, None);
        assert_eq!(
            p.store
                .get_access_token(&r.access_token)
                .await
                .unwrap()
                .unwrap()
                .acr,
            None
        );
    }

    /// A3: ログインから 90 日を過ぎた RT は、回し続けていても使えない。
    #[tokio::test]
    async fn refresh_past_the_absolute_lifetime_is_refused() {
        let p = provider();
        let c = client("public-app");
        let limit = crate::store::REFRESH_ABSOLUTE_MAX_SECS;
        for (tok, age, ok) in [
            ("RT-young", limit - 3600, true),
            ("RT-old", limit + 3600, false),
        ] {
            let t = RefreshToken {
                auth_time: Some(now() - age),
                ..rt_bound(tok, "public-app", "openid offline_access", "KEY-A")
            };
            p.store.save_refresh_token(t).await.unwrap();
            let r = RefreshTokenGrant
                .handle(
                    &p,
                    &c,
                    &form(&[("refresh_token", tok)]),
                    Some("KEY-A".into()),
                )
                .await;
            assert_eq!(r.is_ok(), ok, "{tok}: {:?}", r.err());
        }
    }

    /// client_secret_basic の confidential client（client 認証が防壁。DPoP 束縛は任意）。
    fn confidential_client(id: &str) -> Client {
        Client {
            token_endpoint_auth_method: "client_secret_basic".into(),
            client_secret: Some("s3cret".into()),
            ..client(id)
        }
    }

    fn form(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// ストアに書けない・読めないときは server_error。invalid_grant にすると RP はコードや RT を捨て、
    /// 200 にすると保存されていないトークンを渡すことになる。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_store_failure_is_a_server_error_not_a_grant_error() {
        for (method, col) in [
            ("PATCH", "accessTokens"),
            ("PATCH", "authCodes"),
            ("GET", "authCodes"),
        ] {
            let (store, fake) = fake_store_and_state().await;
            let p = provider().with_store(store);
            p.store.save_code(base_code("C1", "rp")).await.unwrap();
            // authCodes の PATCH は 2 回ある（used の CAS と、発行したトークンの紐付け）。後の方を落とす。
            if (method, col) == ("PATCH", "authCodes") {
                fake.fail_once_with("PATCH", "authCodes", Some("C1"), axum::http::StatusCode::OK);
            }
            fake.fail_once(method, col, None);
            let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
            let r = AuthorizationCodeGrant
                .handle(&p, &client("rp"), &f, None)
                .await;
            assert!(
                matches!(r, Err(OAuthError::ServerError(_))),
                "{method} {col}: {:?}",
                r.err()
            );
        }

        let (store, fake) = fake_store_and_state().await;
        let p = provider().with_store(store);
        p.store
            .save_refresh_token(rt("RT0", "rp", "openid offline_access"))
            .await
            .unwrap();
        fake.fail_once("GET", "refreshTokens", Some("RT0"));
        let r = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        assert!(
            matches!(r, Err(OAuthError::ServerError(_))),
            "{:?}",
            r.err()
        );
        let again = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        assert!(
            again.is_ok(),
            "障害が明けたら同じ RT で続けられる: {:?}",
            again.err()
        );
    }

    #[tokio::test]
    async fn auth_code_happy_path_issues_tokens() {
        let p = provider();
        let c = client("rp");
        p.store.save_code(base_code("C1", "rp")).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, None)
            .await
            .unwrap();
        assert!(!r.access_token.is_empty());
        assert_eq!(r.token_type, "Bearer");
        assert!(r.id_token.is_some());
        assert!(r.refresh_token.is_none()); // offline_access 無し
    }

    /// いつも署名に失敗する鍵（KMS が答えない場合の代わり）。誤りの文に鍵の道を入れる。
    struct FailingSigner;
    #[async_trait::async_trait]
    impl crate::jws::JwsSigner for FailingSigner {
        fn alg(&self) -> &str {
            "ES256"
        }
        async fn sign(&self, _claims: &serde_json::Value) -> Result<String, String> {
            Err("kms sign 403 projects/p/locations/global/keyRings/r/cryptoKeys/k".into())
        }
        fn public_jwk(&self) -> serde_json::Value {
            serde_json::json!({})
        }
    }

    /// 署名できなければ token の口は server_error で断り、token を返さず、署名の誤りの文も RP に出さない（NF-2）。
    #[tokio::test]
    async fn a_signing_failure_refuses_without_tokens_or_the_kms_message() {
        let p = provider().with_signer(std::sync::Arc::new(FailingSigner));
        let c = client("rp");
        p.store.save_code(base_code("C1", "rp")).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        match AuthorizationCodeGrant.handle(&p, &c, &f, None).await {
            Err(OAuthError::ServerError(m)) => {
                assert!(!m.contains("projects/"), "{m}");
                // 署名の前に access token を保存していれば、ここで 1 件消える。
                let gone = p.store.revoke_account("user@example.com", "").await;
                assert_eq!(gone.access_tokens, 0);
            }
            other => panic!(
                "server_error で断っていない: {:?}",
                other.map(|r| r.token_type)
            ),
        }
    }

    fn id_token_claims(id_token: &str) -> serde_json::Value {
        let payload = id_token.split('.').nth(1).unwrap();
        serde_json::from_slice(&crate::es256::b64url_decode(payload).unwrap()).unwrap()
    }

    #[tokio::test]
    async fn id_token_names_the_issuer_the_client_and_the_request_nonce() {
        let p = provider();
        p.store
            .save_code(AuthorizationCode {
                nonce: Some("n-0S6".into()),
                ..base_code("C1", "rp")
            })
            .await
            .unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &client("rp"), &f, None)
            .await
            .unwrap();
        let claims = id_token_claims(&r.id_token.unwrap());
        assert_eq!(claims["iss"], "https://op.example.com");
        assert_eq!(claims["aud"], "rp");
        assert_eq!(claims["nonce"], "n-0S6");
    }

    // 回帰: 盗んだ refresh token を攻撃者の DPoP 鍵に付け替える攻撃が拒否される（RFC 9449 §5）。
    // 元は PoC（攻撃成立）として書いた。jkt 束縛照合の追加により InvalidDpopProof で弾かれる。
    #[tokio::test]
    async fn regression_stolen_refresh_token_cannot_rebind_to_attacker_key() {
        let p = provider();
        // 本番の demo-rp と同じ: public(none) かつ dpop_bound=true。
        let mut c = client("public-app");
        c.dpop_bound = true;

        // 被害者の RT は発行時に被害者の鍵へ束縛済み（public-app は dpop_bound ゆえ常に束縛）。
        p.store
            .save_refresh_token(rt_bound(
                "STOLEN_RT",
                "public-app",
                "openid offline_access",
                "VICTIM-KEY",
            ))
            .await
            .unwrap();

        // 攻撃者は自分の鍵の proof を提示（token endpoint が検証して注入する jkt は攻撃者鍵）。
        let r = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", "STOLEN_RT")]),
                Some("ATTACKER-KEY".into()),
            )
            .await;
        assert!(
            matches!(r, Err(OAuthError::InvalidDpopProof(_))),
            "別鍵への付け替えは拒否されるべき"
        );
        // 被害者の RT は消費されていない（DoS 防止）。正規の鍵でなら依然使える。
        assert!(
            p.store
                .get_refresh_token("STOLEN_RT")
                .await
                .unwrap()
                .is_some()
        );
    }

    // 正規経路: 一致する鍵なら成功し、ローテーション後の RT も同じ鍵束縛を引き継ぐ。
    #[tokio::test]
    async fn refresh_with_matching_dpop_key_succeeds_and_keeps_binding() {
        let p = provider();
        let mut c = client("public-app");
        c.dpop_bound = true;
        p.store
            .save_refresh_token(rt_bound(
                "RT1",
                "public-app",
                "openid offline_access",
                "KEY-A",
            ))
            .await
            .unwrap();
        let r = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", "RT1")]),
                Some("KEY-A".into()),
            )
            .await
            .unwrap();
        assert_eq!(r.token_type, "DPoP");
        // 発行された access token が同じ鍵に cnf.jkt 束縛されている。
        let at = p
            .store
            .get_access_token(&r.access_token)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(at.jkt.as_deref(), Some("KEY-A"));
        // ローテーションした新 RT も KEY-A 束縛を引き継ぐ。
        let new_rt = r.refresh_token.unwrap();
        assert_eq!(
            p.store
                .get_refresh_token(&new_rt)
                .await
                .unwrap()
                .unwrap()
                .jkt
                .as_deref(),
            Some("KEY-A")
        );
    }

    // public client の束縛なし RT は拒否（client 認証が無く bearer 長命資格情報になるため）。
    #[tokio::test]
    async fn refresh_unbound_for_public_client_rejected() {
        let p = provider();
        let c = client("public-app"); // public(none)
        p.store
            .save_refresh_token(rt("RT1", "public-app", "openid offline_access"))
            .await
            .unwrap();
        let r = RefreshTokenGrant
            .handle(&p, &c, &form(&[("refresh_token", "RT1")]), None)
            .await;
        assert!(matches!(r, Err(OAuthError::InvalidGrant(_))));
    }

    // confidential client は束縛なし RT でも client 認証が防壁になるため許可（標準 Bearer）。
    #[tokio::test]
    async fn refresh_unbound_for_confidential_client_allowed() {
        let p = provider();
        let c = confidential_client("conf-rp");
        p.store
            .save_refresh_token(rt("RT1", "conf-rp", "openid offline_access"))
            .await
            .unwrap();
        let r = RefreshTokenGrant
            .handle(&p, &c, &form(&[("refresh_token", "RT1")]), None)
            .await
            .unwrap();
        assert_eq!(r.token_type, "Bearer");
    }

    // 対照: authorization_code 経路は元から jkt 照合あり（refresh も同等になったことの確認）。
    #[tokio::test]
    async fn contrast_auth_code_rejects_mismatched_dpop_jkt() {
        let p = provider();
        let c = client("public-app");
        let mut code = base_code("C1", "public-app");
        code.dpop_jkt = Some("VICTIM-KEY-THUMBPRINT".into());
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, Some("ATTACKER-KEY-THUMBPRINT".into()))
            .await;
        assert!(matches!(r, Err(OAuthError::InvalidDpopProof(_))));
    }

    /// A4: コードの再利用を見つけたら、そのコードから出た RT が回された後でも、後継の RT ごと使えなくする。
    async fn code_reuse_after_rotation_revokes_the_rotated_refresh_token(p: Provider) {
        let c = client("rp");
        let mut code = base_code("C1", "rp");
        code.scope = "openid offline_access".into();
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let first = AuthorizationCodeGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await
            .unwrap();
        let rt0 = first.refresh_token.unwrap();
        let rotated = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", rt0.as_str())]),
                Some("KEY-A".into()),
            )
            .await
            .unwrap()
            .refresh_token
            .unwrap();

        let again = AuthorizationCodeGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await;
        assert!(matches!(again, Err(OAuthError::InvalidGrant(_))));
        let after = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", rotated.as_str())]),
                Some("KEY-A".into()),
            )
            .await;
        assert!(
            matches!(after, Err(OAuthError::InvalidGrant(_))),
            "回された後の RT が使えた: {:?}",
            after.map(|r| r.refresh_token)
        );
    }

    /// 漏れた使用済みのコードを、別の client が出し直しても、同じ client を名乗って verifier 無しで出し直しても、
    /// 期限切れの後に出し直しても、正規の利用者の RT は消えない。
    async fn a_leaked_used_code_cannot_revoke_the_owners_refresh_token(p: Provider) {
        let c = client("rp");
        for (code_id, expires_in) in [("C-other", 600), ("C-no-verifier", 600), ("C-expired", 2)] {
            let mut code = base_code(code_id, "rp");
            code.scope = "openid offline_access".into();
            code.expires_at = now() + expires_in;
            code.code_challenge = Some(b64url(Sha256::digest(b"VERIFIER")));
            p.store.save_code(code).await.unwrap();
            let f = form(&[
                ("code", code_id),
                ("redirect_uri", "https://rp/cb"),
                ("code_verifier", "VERIFIER"),
            ]);
            let rt = AuthorizationCodeGrant
                .handle(&p, &c, &f, Some("KEY-A".into()))
                .await
                .unwrap()
                .refresh_token
                .unwrap();
            if code_id == "C-expired" {
                tokio::time::sleep(std::time::Duration::from_millis(3100)).await;
                let again = AuthorizationCodeGrant
                    .handle(&p, &c, &f, Some("KEY-A".into()))
                    .await;
                assert!(matches!(again, Err(OAuthError::InvalidGrant(_))));
            } else if code_id == "C-no-verifier" {
                // 公開 client は client_id を名乗るだけで通る。コードだけ持つ第三者は verifier を出せない。
                let bare = form(&[("code", code_id), ("redirect_uri", "https://rp/cb")]);
                let evil = AuthorizationCodeGrant.handle(&p, &c, &bare, None).await;
                assert!(matches!(evil, Err(OAuthError::InvalidGrant(_))));
            } else {
                let evil = AuthorizationCodeGrant
                    .handle(&p, &client("evil"), &f, None)
                    .await;
                assert!(matches!(evil, Err(OAuthError::InvalidGrant(_))));
            }
            let still = RefreshTokenGrant
                .handle(
                    &p,
                    &c,
                    &form(&[("refresh_token", rt.as_str())]),
                    Some("KEY-A".into()),
                )
                .await;
            assert!(
                still.is_ok(),
                "{code_id}: 正規の利用者の RT が消えた: {:?}",
                still.err()
            );
        }
    }

    #[tokio::test]
    async fn a_leaked_used_code_cannot_revoke_the_owners_refresh_token_in_memory() {
        a_leaked_used_code_cannot_revoke_the_owners_refresh_token(provider()).await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_leaked_used_code_cannot_revoke_the_owners_refresh_token_in_firestore() {
        let (host, _state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let store = std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs));
        a_leaked_used_code_cannot_revoke_the_owners_refresh_token(provider().with_store(store))
            .await;
    }

    #[tokio::test]
    async fn code_reuse_after_rotation_revokes_the_rotated_refresh_token_in_memory() {
        code_reuse_after_rotation_revokes_the_rotated_refresh_token(provider()).await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn code_reuse_after_rotation_revokes_the_rotated_refresh_token_in_firestore() {
        let (host, _state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let store = std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs));
        code_reuse_after_rotation_revokes_the_rotated_refresh_token(provider().with_store(store))
            .await;
    }

    #[tokio::test]
    async fn auth_code_dpop_jkt_binding_enforced() {
        let p = provider();
        let c = client("rp");
        let mut code = base_code("C1", "rp");
        code.dpop_jkt = Some("JKT-A".into());
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        // 束縛済み jkt と proof jkt 不一致は拒否。
        assert!(matches!(
            AuthorizationCodeGrant
                .handle(&p, &c, &f, Some("JKT-B".into()))
                .await,
            Err(OAuthError::InvalidDpopProof(_))
        ));
        // 一致なら DPoP トークンを発行。
        let mut code2 = base_code("C1", "rp");
        code2.dpop_jkt = Some("JKT-A".into());
        p.store.save_code(code2).await.unwrap();
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, Some("JKT-A".into()))
            .await
            .unwrap();
        assert_eq!(r.token_type, "DPoP");
    }

    #[tokio::test]
    async fn auth_code_offline_access_issues_refresh() {
        // DPoP 束縛して発行（public client は B-5 で束縛必須）。
        let p = provider();
        let c = client("rp");
        let mut code = base_code("C1", "rp");
        code.scope = "openid offline_access".into();
        code.dpop_jkt = Some("KEY-A".into());
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await
            .unwrap();
        assert!(r.refresh_token.is_some());
    }

    // B-5: public client + offline_access + DPoP 束縛なし → refresh を発行しない（発行時点で塞ぐ）。
    #[tokio::test]
    async fn offline_access_public_unbound_issues_no_refresh() {
        let p = provider();
        let c = client("rp"); // public(none)
        let mut code = base_code("C1", "rp");
        code.scope = "openid offline_access".into();
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, None)
            .await
            .unwrap();
        assert!(r.refresh_token.is_none());
    }

    // B-5: confidential client は束縛なしでも refresh 発行（client 認証が防壁）。
    #[tokio::test]
    async fn offline_access_confidential_unbound_issues_refresh() {
        let p = provider();
        let c = confidential_client("conf-rp");
        let mut code = base_code("C1", "conf-rp");
        code.scope = "openid offline_access".into();
        p.store.save_code(code).await.unwrap();
        let f = form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]);
        let r = AuthorizationCodeGrant
            .handle(&p, &c, &f, None)
            .await
            .unwrap();
        assert!(r.refresh_token.is_some());
    }

    // B-4: 消費済み RT の再提示 → 再利用検知 → invalid_grant、かつ系列全体を失効する。
    #[tokio::test]
    async fn refresh_reuse_detected_revokes_family() {
        let p = provider();
        let c = client("public-app");
        p.store
            .save_refresh_token(rt_bound(
                "RT1",
                "public-app",
                "openid offline_access",
                "KEY-A",
            ))
            .await
            .unwrap();
        let f = form(&[("refresh_token", "RT1")]);
        // 正常ローテーション: RT1 -> RT2（RT1 は used、replaced_by=RT2）。
        let r1 = RefreshTokenGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await
            .unwrap();
        let rt2 = r1.refresh_token.clone().unwrap();
        // RT1 を再提示 → 再利用検知 → invalid_grant。
        let reuse = RefreshTokenGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await;
        assert!(matches!(reuse, Err(OAuthError::InvalidGrant(_))));
        // 系列失効: 後継 RT2 も無効化されている。
        let f2 = form(&[("refresh_token", rt2.as_str())]);
        let after = RefreshTokenGrant
            .handle(&p, &c, &f2, Some("KEY-A".into()))
            .await;
        assert!(matches!(after, Err(OAuthError::InvalidGrant(_))));
    }

    // B-4(property): N 回ローテーションした系列で最古 RT を再利用 → 系列全体（最新含む）が失効。
    #[tokio::test]
    async fn refresh_reuse_revokes_family_any_length() {
        for n in 1..=6usize {
            let p = provider();
            let c = client("public-app");
            p.store
                .save_refresh_token(rt_bound(
                    "RT0",
                    "public-app",
                    "openid offline_access",
                    "KEY-A",
                ))
                .await
                .unwrap();
            let mut current = "RT0".to_string();
            let mut chain = vec!["RT0".to_string()];
            for _ in 0..n {
                let r = RefreshTokenGrant
                    .handle(
                        &p,
                        &c,
                        &form(&[("refresh_token", current.as_str())]),
                        Some("KEY-A".into()),
                    )
                    .await
                    .unwrap();
                current = r.refresh_token.unwrap();
                chain.push(current.clone());
            }
            // 最古 RT0（used 済）を再提示 → 再利用検知 → invalid_grant。
            let reuse = RefreshTokenGrant
                .handle(
                    &p,
                    &c,
                    &form(&[("refresh_token", "RT0")]),
                    Some("KEY-A".into()),
                )
                .await;
            assert!(matches!(reuse, Err(OAuthError::InvalidGrant(_))), "n={n}");
            for t in &chain {
                assert!(
                    p.store.get_refresh_token(t).await.unwrap().is_none(),
                    "n={n} {t} 残存"
                );
            }
        }
    }

    async fn reuse_after_many_rotations_revokes_the_whole_family(p: Provider) {
        let c = client("public-app");
        p.store
            .save_refresh_token(rt_bound(
                "RT0",
                "public-app",
                "openid offline_access",
                "KEY-A",
            ))
            .await
            .unwrap();
        let mut chain = vec!["RT0".to_string()];
        for _ in 0..100 {
            let r = RefreshTokenGrant
                .handle(
                    &p,
                    &c,
                    &form(&[("refresh_token", chain.last().unwrap().as_str())]),
                    Some("KEY-A".into()),
                )
                .await
                .unwrap();
            chain.push(r.refresh_token.unwrap());
        }
        let reuse = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", "RT0")]),
                Some("KEY-A".into()),
            )
            .await;
        assert!(matches!(reuse, Err(OAuthError::InvalidGrant(_))));
        for t in &chain {
            assert!(
                p.store.get_refresh_token(t).await.unwrap().is_none(),
                "{t} が残っている（最新は {}）",
                chain.last().unwrap()
            );
        }
    }

    // B-4: 系列の長さに上限を置かない。64 回で止めていた頃は、最新の RT が残った。
    #[tokio::test]
    async fn reuse_after_100_rotations_revokes_the_whole_family_in_memory() {
        reuse_after_many_rotations_revokes_the_whole_family(provider()).await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn reuse_after_100_rotations_revokes_the_whole_family_in_firestore() {
        let (host, _state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let store = std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs));
        reuse_after_many_rotations_revokes_the_whole_family(provider().with_store(store)).await;
    }

    /// 並行する要求を、ローテーションの CAS（mark_refresh_used）の直後に差し込む store。
    /// RevokeAfterMark: CAS が通った直後に、古い RT の再利用による系列の失効が走る。
    /// LoseTheCas: CAS の直前に、別のローテーションが先に古い RT を使用済みにする。
    /// SignOutEverywhere: 全部の端末からのログアウトが時刻を書き、refreshTokens を探した（古い RT だけが見えた）後に
    /// 新しい RT を保存し、CAS が通った後に、失効が古い RT を消す。
    /// SignOutWhileLinking: コードの交換が AT・RT を保存した後、コードに紐付ける間に、ログアウトが時刻を書く。
    /// SignOutWhileSavingAccess: CIBA が AT を保存する間に、ログアウトが時刻を書く。
    /// どちらも失効の query が新しい札を見たかどうか分からない形で、残すかどうかは発行の後の確かめだけが決める。
    #[derive(Clone, Copy)]
    enum Interleave {
        RevokeAfterMark,
        RevokeBeforeMark,
        LoseTheCas,
        #[cfg(feature = "gcp")]
        SignOutEverywhere,
        #[cfg(feature = "gcp")]
        SignOutWhileLinking,
        #[cfg(feature = "gcp")]
        SignOutWhileSavingAccess,
    }

    use crate::store::StoreResult;

    struct Interleaving {
        inner: std::sync::Arc<dyn Store>,
        mode: Interleave,
        saved: std::sync::Mutex<Vec<String>>,
        saved_access: std::sync::Mutex<Vec<String>>,
        /// SignOutEverywhere でログアウトの時刻を書く先。
        #[cfg(feature = "gcp")]
        docs: Option<std::sync::Arc<dyn crate::document_store::DocumentStore>>,
    }

    impl Interleaving {
        #[cfg(feature = "gcp")]
        async fn sign_out_if(&self, when: Interleave) {
            if std::mem::discriminant(&self.mode) == std::mem::discriminant(&when) {
                crate::registration::mark_signed_out(
                    self.docs.as_deref().unwrap(),
                    "user@example.com",
                )
                .await
                .unwrap();
            }
        }
    }

    #[async_trait]
    impl Store for Interleaving {
        async fn save_interaction(&self, i: crate::model::Interaction) {
            self.inner.save_interaction(i).await
        }
        async fn get_interaction(&self, uid: &str) -> Option<crate::model::Interaction> {
            self.inner.get_interaction(uid).await
        }
        async fn consume_interaction(&self, uid: &str) -> bool {
            self.inner.consume_interaction(uid).await
        }
        async fn complete_interaction(&self, uid: &str, account_id: &str, auth_time: u64) -> bool {
            self.inner
                .complete_interaction(uid, account_id, auth_time)
                .await
        }
        async fn save_session(&self, s: crate::model::Session) -> StoreResult<()> {
            self.inner.save_session(s).await
        }
        async fn get_session(&self, sid: &str) -> StoreResult<Option<crate::model::Session>> {
            self.inner.get_session(sid).await
        }
        async fn revoke_account(
            &self,
            account_id: &str,
            keep_sid: &str,
        ) -> crate::store::RevocationCounts {
            self.inner.revoke_account(account_id, keep_sid).await
        }
        async fn delete_session(&self, sid: &str) -> StoreResult<()> {
            self.inner.delete_session(sid).await
        }
        async fn save_code(&self, c: AuthorizationCode) -> StoreResult<()> {
            self.inner.save_code(c).await
        }
        async fn take_code(&self, code: &str) -> StoreResult<crate::store::CodeTake> {
            self.inner.take_code(code).await
        }
        async fn revoke_code_tokens(&self, code: &str) {
            self.inner.revoke_code_tokens(code).await
        }
        async fn link_issued_tokens(
            &self,
            code: &str,
            at: &str,
            rt: Option<&str>,
        ) -> StoreResult<()> {
            #[cfg(feature = "gcp")]
            self.sign_out_if(Interleave::SignOutWhileLinking).await;
            self.inner.link_issued_tokens(code, at, rt).await
        }
        async fn save_access_token(&self, t: AccessToken) -> StoreResult<()> {
            self.saved_access.lock().unwrap().push(t.token.clone());
            let r = self.inner.save_access_token(t).await;
            #[cfg(feature = "gcp")]
            self.sign_out_if(Interleave::SignOutWhileSavingAccess).await;
            r
        }
        async fn get_access_token(&self, token: &str) -> StoreResult<Option<AccessToken>> {
            self.inner.get_access_token(token).await
        }
        async fn revoke_access_token(&self, token: &str) -> StoreResult<()> {
            self.inner.revoke_access_token(token).await
        }
        async fn consume_mandate_if_unused(&self, token: &str) -> Result<bool, String> {
            self.inner.consume_mandate_if_unused(token).await
        }
        async fn save_refresh_token(&self, t: RefreshToken) -> StoreResult<()> {
            #[cfg(feature = "gcp")]
            if t.token != "RT0" {
                self.sign_out_if(Interleave::SignOutEverywhere).await;
            }
            self.saved.lock().unwrap().push(t.token.clone());
            self.inner.save_refresh_token(t).await
        }
        async fn get_refresh_token(&self, token: &str) -> StoreResult<Option<RefreshToken>> {
            self.inner.get_refresh_token(token).await
        }
        async fn revoke_refresh_token(&self, token: &str) -> StoreResult<()> {
            self.inner.revoke_refresh_token(token).await
        }
        async fn mark_refresh_used(
            &self,
            token: &str,
            replaced_by: Option<&str>,
        ) -> StoreResult<bool> {
            match self.mode {
                Interleave::LoseTheCas => {
                    assert!(
                        self.inner
                            .mark_refresh_used(token, Some("WINNER"))
                            .await
                            .unwrap()
                    );
                    self.inner.mark_refresh_used(token, replaced_by).await
                }
                Interleave::RevokeBeforeMark => {
                    let family = self
                        .inner
                        .get_refresh_token(token)
                        .await
                        .unwrap()
                        .map_or_default(|t| t.family_id);
                    self.inner.revoke_refresh_family(&family, token).await;
                    self.inner.mark_refresh_used(token, replaced_by).await
                }
                Interleave::RevokeAfterMark => {
                    let won = self.inner.mark_refresh_used(token, replaced_by).await;
                    let family = self
                        .inner
                        .get_refresh_token(token)
                        .await
                        .unwrap()
                        .map_or_default(|t| t.family_id);
                    self.inner.revoke_refresh_family(&family, token).await;
                    won
                }
                #[cfg(feature = "gcp")]
                Interleave::SignOutEverywhere => {
                    let won = self.inner.mark_refresh_used(token, replaced_by).await;
                    self.inner.revoke_refresh_token(token).await.unwrap();
                    won
                }
                #[cfg(feature = "gcp")]
                Interleave::SignOutWhileLinking | Interleave::SignOutWhileSavingAccess => {
                    self.inner.mark_refresh_used(token, replaced_by).await
                }
            }
        }
        async fn revoke_refresh_family(&self, family_id: &str, start_token: &str) {
            self.inner
                .revoke_refresh_family(family_id, start_token)
                .await
        }
        async fn refresh_family_revoked(&self, family_id: &str) -> StoreResult<bool> {
            self.inner.refresh_family_revoked(family_id).await
        }
        async fn find_account(&self, sub: &str) -> crate::model::Account {
            self.inner.find_account(sub).await
        }
    }

    async fn rotate_rt0_with(
        inner: std::sync::Arc<dyn Store>,
        mode: Interleave,
    ) -> (Provider, Result<TokenResponse, OAuthError>, Vec<String>) {
        inner
            .save_refresh_token(rt("RT0", "rp", "openid offline_access"))
            .await
            .unwrap();
        let store = std::sync::Arc::new(Interleaving {
            inner,
            mode,
            saved: std::sync::Mutex::new(vec![]),
            saved_access: std::sync::Mutex::new(vec![]),
            #[cfg(feature = "gcp")]
            docs: None,
        });
        let p = provider().with_store(store.clone());
        let r = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        let saved = store.saved.lock().unwrap().clone();
        (p, r, saved)
    }

    /// ローテーションの CAS の直後に古い RT の再利用で系列が失効しても、新しい RT は系列から外れて生き残らない。
    async fn a_revoke_right_after_the_cas_reaches_the_new_rt(inner: std::sync::Arc<dyn Store>) {
        let (p, r, saved) = rotate_rt0_with(inner, Interleave::RevokeAfterMark).await;
        assert!(
            matches!(r, Err(OAuthError::InvalidGrant(_))),
            "書き込みの後の札の確かめで断る"
        );
        for t in saved.iter().filter(|t| t.as_str() != "RT0") {
            assert!(
                p.store.get_refresh_token(t).await.unwrap().is_none(),
                "系列の失効の後に新しい RT {t} が生き残っている"
            );
            let again = RefreshTokenGrant
                .handle(
                    &p,
                    &confidential_client("rp"),
                    &form(&[("refresh_token", t.as_str())]),
                    None,
                )
                .await;
            assert!(matches!(again, Err(OAuthError::InvalidGrant(_))));
        }
    }

    /// CAS に負けたローテーションは invalid_grant で、先に保存した新しい RT を残さない。
    async fn a_rotation_that_loses_the_cas_leaves_no_new_rt(inner: std::sync::Arc<dyn Store>) {
        let (p, r, saved) = rotate_rt0_with(inner, Interleave::LoseTheCas).await;
        assert!(matches!(r, Err(OAuthError::InvalidGrant(_))));
        let new_rts: Vec<&String> = saved.iter().filter(|t| t.as_str() != "RT0").collect();
        assert_eq!(new_rts.len(), 1, "新しい RT は先に 1 つ保存される");
        assert!(
            p.store
                .get_refresh_token(new_rts[0])
                .await
                .unwrap()
                .is_none(),
            "負けたローテーションの新しい RT が残っている"
        );
    }

    #[cfg(feature = "gcp")]
    async fn fake_store() -> std::sync::Arc<dyn Store> {
        fake_store_and_state().await.0
    }

    #[cfg(feature = "gcp")]
    async fn fake_store_and_state() -> (
        std::sync::Arc<dyn Store>,
        std::sync::Arc<crate::firestore::fake_firestore::FakeState>,
    ) {
        let (host, state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        (
            std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs)),
            state,
        )
    }

    /// 新しい RT を保存した後、古い RT の CAS の前に失効が走っても（main の順では F3 の窓）、
    /// 書き込みの後の札の確かめで断り、新しい RT は残らない。
    async fn a_revoke_between_the_save_and_the_cas_is_caught(inner: std::sync::Arc<dyn Store>) {
        let (p, r, saved) = rotate_rt0_with(inner, Interleave::RevokeBeforeMark).await;
        assert!(matches!(r, Err(OAuthError::InvalidGrant(_))));
        let new_rts: Vec<&String> = saved.iter().filter(|t| t.as_str() != "RT0").collect();
        assert_eq!(new_rts.len(), 1);
        assert!(
            p.store
                .get_refresh_token(new_rts[0])
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_revoke_between_the_save_and_the_cas_is_caught_in_memory() {
        a_revoke_between_the_save_and_the_cas_is_caught(std::sync::Arc::new(
            crate::store::MemoryStore::default(),
        ))
        .await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_revoke_between_the_save_and_the_cas_is_caught_in_firestore() {
        a_revoke_between_the_save_and_the_cas_is_caught(fake_store().await).await;
    }

    /// 後片付けで消せなかった RT（削除の誤りが続く F4、先頭の読みの誤りが続く F5）も、札があるので使えない。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn an_rt_the_cleanup_could_not_delete_is_still_refused() {
        for (method, target) in [("DELETE", "RT1"), ("GET", "RT0")] {
            let (store, fake) = fake_store_and_state().await;
            let p = provider().with_store(store);
            p.store
                .save_refresh_token(rt("RT0", "rp", "openid offline_access"))
                .await
                .unwrap();
            let r1 = RefreshTokenGrant
                .handle(
                    &p,
                    &confidential_client("rp"),
                    &form(&[("refresh_token", "RT0")]),
                    None,
                )
                .await;
            let rt1 = r1.unwrap().refresh_token.unwrap();
            let target = if target == "RT1" {
                rt1.clone()
            } else {
                target.to_string()
            };
            for _ in 0..8 {
                fake.fail_once(method, "refreshTokens", Some(&target));
            }
            // 失効そのもの（札＋後片付け）を store で走らせる。grants を通すと、grants の読みが先に誤りを受け取る。
            p.store.revoke_refresh_family("fam-test", "RT0").await;
            assert!(
                p.store.get_refresh_token(&rt1).await.unwrap().is_some(),
                "{method} の誤りで後片付けが {rt1} を消せていない前提"
            );
            let again = RefreshTokenGrant
                .handle(
                    &p,
                    &confidential_client("rp"),
                    &form(&[("refresh_token", rt1.as_str())]),
                    None,
                )
                .await;
            assert!(
                matches!(again, Err(OAuthError::InvalidGrant(_))),
                "{method}: 消し残った {rt1} でローテーションできた"
            );
        }
    }

    /// 札を引けない（ストアの誤り）ときは server_error で断る。invalid_grant だと RP が RT を捨てる。
    /// 1 回目（使用済みにする前）なら RT はそのまま、障害が明けたら同じ RT で続けられる。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_failed_tombstone_lookup_refuses_the_rotation() {
        let (store, fake) = fake_store_and_state().await;
        let p = provider().with_store(store);
        p.store
            .save_refresh_token(rt("RT0", "rp", "openid offline_access"))
            .await
            .unwrap();
        fake.fail_once("GET", "refreshFamilyRevocations", Some("fam-test"));
        let r = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        assert!(
            matches!(r, Err(OAuthError::ServerError(_))),
            "{:?}",
            r.err()
        );
        assert!(
            !p.store
                .get_refresh_token("RT0")
                .await
                .unwrap()
                .unwrap()
                .used
        );
        let again = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        assert!(again.is_ok(), "{:?}", again.err());
    }

    /// 古い RT を使用済みにする書き込み、またはその後の札の確認が誤ったときは server_error。
    /// 先に作った新しい RT と AT は渡していないので消す。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_failure_after_minting_discards_the_unissued_tokens() {
        for case in ["mark", "second lookup"] {
            let (store, fake) = fake_store_and_state().await;
            let p = provider().with_store(store);
            p.store
                .save_refresh_token(rt("RT0", "rp", "openid offline_access"))
                .await
                .unwrap();
            match case {
                "mark" => fake.fail_once("PATCH", "refreshTokens", Some("RT0")),
                _ => {
                    // 1 回目は「札は無い」（404）で通し、2 回目を落とす。
                    fake.fail_once_with(
                        "GET",
                        "refreshFamilyRevocations",
                        Some("fam-test"),
                        axum::http::StatusCode::NOT_FOUND,
                    );
                    fake.fail_once("GET", "refreshFamilyRevocations", Some("fam-test"));
                }
            }
            let r = RefreshTokenGrant
                .handle(
                    &p,
                    &confidential_client("rp"),
                    &form(&[("refresh_token", "RT0")]),
                    None,
                )
                .await;
            assert!(
                matches!(r, Err(OAuthError::ServerError(_))),
                "{case}: {:?}",
                r.err()
            );
            let left = |col: &str| {
                fake.doc_ids(col)
                    .into_iter()
                    .filter(|id| id != "RT0")
                    .count()
            };
            assert_eq!(left("refreshTokens"), 0, "{case}: 渡していない RT が残った");
            assert_eq!(left("accessTokens"), 0, "{case}: 渡していない AT が残った");
        }
    }

    /// familyId を持たない RT（2026-06-11 より前に始まった鎖）はローテーションせず、ログインし直させる。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn an_rt_without_a_family_is_not_rotated() {
        for store in [
            std::sync::Arc::new(crate::store::MemoryStore::default()) as std::sync::Arc<dyn Store>,
            fake_store().await,
        ] {
            let p = provider().with_store(store);
            p.store
                .save_refresh_token(RefreshToken {
                    family_id: String::new(),
                    ..rt("LEGACY", "rp", "openid offline_access")
                })
                .await
                .unwrap();
            let r = RefreshTokenGrant
                .handle(
                    &p,
                    &confidential_client("rp"),
                    &form(&[("refresh_token", "LEGACY")]),
                    None,
                )
                .await;
            assert!(matches!(r, Err(OAuthError::InvalidGrant(_))));
            assert!(
                !p.store
                    .get_refresh_token("LEGACY")
                    .await
                    .unwrap()
                    .unwrap()
                    .used
            );
        }
    }

    /// familyId の欄そのものが無い Firestore の文書（2026-06-11 より前の書き方）も、空と同じく断る。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn an_rt_document_without_the_family_field_is_not_rotated() {
        let (host, _state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let exp = crate::firestore::rfc3339(now() + 3600);
        fs.set_doc(
            "refreshTokens",
            "OLD",
            serde_json::json!({
                "clientId": crate::firestore::s("rp"),
                "accountId": crate::firestore::s("user@example.com"),
                "scope": crate::firestore::s("openid offline_access"),
                "expiresAt": crate::firestore::ts(&exp),
                "used": crate::firestore::b(false),
            }),
        )
        .await
        .unwrap();
        let p = provider().with_store(std::sync::Arc::new(
            crate::firestore_store::FirestoreStore::new(fs),
        ));
        let r = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "OLD")]),
                None,
            )
            .await;
        assert!(matches!(r, Err(OAuthError::InvalidGrant(_))));
        assert!(
            !p.store
                .get_refresh_token("OLD")
                .await
                .unwrap()
                .unwrap()
                .used
        );
    }

    /// 後片付けは 1 回の失効で扱う RT の数に上限があり（F6）、上限を超えた鎖でも必ず終わる。残った RT も札で使えない。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_cleanup_longer_than_its_limit_stops_and_the_rest_is_still_refused() {
        let store = fake_store().await;
        let p = provider().with_store(store);
        let n = crate::firestore_store::REVOKE_MAX_RTS + 5;
        for k in 0..n {
            let next = (k + 1 < n).then(|| format!("C{}", k + 1));
            let mut t = rt(&format!("C{k}"), "rp", "openid offline_access");
            t.used = next.is_some();
            t.replaced_by = next;
            p.store.save_refresh_token(t).await.unwrap();
        }
        let reuse = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "C0")]),
                None,
            )
            .await;
        assert!(matches!(reuse, Err(OAuthError::InvalidGrant(_))));
        let last = format!("C{}", n - 1);
        assert!(
            p.store.get_refresh_token(&last).await.unwrap().is_some(),
            "上限を超えた所は後片付けで消えていない前提"
        );
        let again = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", last.as_str())]),
                None,
            )
            .await;
        assert!(matches!(again, Err(OAuthError::InvalidGrant(_))));
    }

    #[tokio::test]
    async fn rotation_racing_a_family_revoke_in_memory() {
        a_revoke_right_after_the_cas_reaches_the_new_rt(std::sync::Arc::new(
            crate::store::MemoryStore::default(),
        ))
        .await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn rotation_racing_a_family_revoke_in_firestore() {
        a_revoke_right_after_the_cas_reaches_the_new_rt(fake_store().await).await;
    }

    #[tokio::test]
    async fn rotation_losing_the_cas_leaves_no_new_rt_in_memory() {
        a_rotation_that_loses_the_cas_leaves_no_new_rt(std::sync::Arc::new(
            crate::store::MemoryStore::default(),
        ))
        .await;
    }

    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn rotation_losing_the_cas_leaves_no_new_rt_in_firestore() {
        a_rotation_that_loses_the_cas_leaves_no_new_rt(fake_store().await).await;
    }

    /// 全部の端末からのログアウトが refreshTokens を探した後に回しが新しい RT を保存し、CAS の後に古い RT が消えても、
    /// 書き込みの後の確かめで断り、新しい RT と AT を残さない（失効の query は新しい RT を見ていない）。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_rotation_racing_sign_out_everywhere_leaves_no_new_tokens() {
        let fs = fs_with_the_account().await;
        let inner: std::sync::Arc<dyn Store> =
            std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs.clone()));
        // 前の確かめ（ログアウトの時刻はまだ無い）は通る。
        inner
            .save_refresh_token(RefreshToken {
                auth_time: Some(now() - 10),
                ..rt("RT0", "rp", "openid offline_access")
            })
            .await
            .unwrap();
        let store = std::sync::Arc::new(Interleaving {
            inner,
            mode: Interleave::SignOutEverywhere,
            saved: std::sync::Mutex::new(vec![]),
            saved_access: std::sync::Mutex::new(vec![]),
            docs: Some(fs.clone()),
        });
        let p = provider()
            .with_firestore(fs.clone())
            .with_store(store.clone());
        let r = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", "RT0")]),
                None,
            )
            .await;
        assert!(
            matches!(r, Err(OAuthError::InvalidGrant(_))),
            "{:?}",
            r.err()
        );
        let new_rts: Vec<String> = store
            .saved
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.as_str() != "RT0")
            .cloned()
            .collect();
        assert_eq!(new_rts.len(), 1, "新しい RT は 1 つ保存される");
        assert!(
            p.store
                .get_refresh_token(&new_rts[0])
                .await
                .unwrap()
                .is_none(),
            "ログアウトに割り込んだ新しい RT が残っている"
        );
        let ats = store.saved_access.lock().unwrap().clone();
        assert_eq!(ats.len(), 1, "AT は 1 つ保存される");
        assert!(
            p.store.get_access_token(&ats[0]).await.unwrap().is_none(),
            "ログアウトに割り込んだ AT が残っている"
        );
        let again = RefreshTokenGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("refresh_token", new_rts[0].as_str())]),
                None,
            )
            .await;
        assert!(matches!(again, Err(OAuthError::InvalidGrant(_))));
    }

    /// accountId が user@example.com のアカウントを持つ fake Firestore（ログアウトの時刻を書く先）。
    #[cfg(feature = "gcp")]
    async fn fs_with_the_account() -> std::sync::Arc<crate::firestore::Firestore> {
        let (host, _state) = crate::firestore::fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let outcome = crate::webauthn::RegOutcome {
            credential_id: "cred-1".into(),
            pub_x: "x".into(),
            pub_y: "y".into(),
            sign_count: 0,
            aaguid: String::new(),
        };
        crate::registration::save_credential(
            &*fs,
            "user@example.com",
            "user@example.com",
            &outcome,
        )
        .await
        .unwrap();
        fs
    }

    /// `mode` で割り込む store と、それを使う provider（アカウントは fs_with_the_account）。
    #[cfg(feature = "gcp")]
    async fn racing_sign_out(mode: Interleave) -> (std::sync::Arc<Interleaving>, Provider) {
        let fs = fs_with_the_account().await;
        let store = std::sync::Arc::new(Interleaving {
            inner: std::sync::Arc::new(crate::firestore_store::FirestoreStore::new(fs.clone())),
            mode,
            saved: std::sync::Mutex::new(vec![]),
            saved_access: std::sync::Mutex::new(vec![]),
            docs: Some(fs.clone()),
        });
        let p = provider().with_firestore(fs).with_store(store.clone());
        (store, p)
    }

    /// 保存した AT（と RT）が、どれも残っていないこと。
    #[cfg(feature = "gcp")]
    async fn assert_none_left(p: &Provider, store: &Interleaving, rts: usize) {
        let ats = store.saved_access.lock().unwrap().clone();
        assert_eq!(ats.len(), 1, "AT は 1 つ保存される");
        assert!(
            p.store.get_access_token(&ats[0]).await.unwrap().is_none(),
            "ログアウトに割り込んだ AT が残っている"
        );
        let saved = store.saved.lock().unwrap().clone();
        assert_eq!(saved.len(), rts);
        for t in saved {
            assert!(
                p.store.get_refresh_token(&t).await.unwrap().is_none(),
                "ログアウトに割り込んだ RT {t} が残っている"
            );
        }
    }

    /// コードの交換が AT・RT を保存した後にログアウトが時刻を書いても（失効の query がそれらを見たとは限らない）、
    /// 紐付けの後の確かめで断り、AT と RT を残さない。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_code_exchange_racing_sign_out_everywhere_leaves_no_tokens() {
        let (store, p) = racing_sign_out(Interleave::SignOutWhileLinking).await;
        p.store
            .save_code(AuthorizationCode {
                scope: "openid offline_access".into(),
                // 前の確かめ（ログアウトの時刻はまだ無い）は通る。
                auth_time: now() - 10,
                ..base_code("C1", "rp")
            })
            .await
            .unwrap();
        let r = AuthorizationCodeGrant
            .handle(
                &p,
                &confidential_client("rp"),
                &form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]),
                None,
            )
            .await;
        assert!(
            matches!(r, Err(OAuthError::InvalidGrant(_))),
            "{:?}",
            r.err()
        );
        assert_none_left(&p, &store, 1).await;
    }

    /// CIBA が AT を保存する間にログアウトが時刻を書いても、保存の後の確かめで断り、AT を残さない。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn a_ciba_poll_racing_sign_out_everywhere_leaves_no_tokens() {
        let (store, p) = racing_sign_out(Interleave::SignOutWhileSavingAccess).await;
        let ciba = std::sync::Arc::new(MemoryCibaStore::default());
        let id = ciba
            .create("rp", "user@example.com", "openid", "msg", None)
            .await
            .unwrap();
        ciba.transition_if_pending(id.as_str(), CibaStatus::Approved)
            .await
            .unwrap();
        let p = p.with_ciba(ciba);
        let r = CibaGrant
            .handle(&p, &client("rp"), &form(&[("auth_req_id", &id.0)]), None)
            .await;
        assert!(
            matches!(r, Err(OAuthError::InvalidGrant(_))),
            "{:?}",
            r.err()
        );
        assert_none_left(&p, &store, 0).await;
    }

    /// signedOutBefore が在るのに時刻として読めなければ、ログアウトしていないとは見なさず server_error で断る。
    #[cfg(feature = "gcp")]
    #[tokio::test]
    async fn an_unreadable_sign_out_time_is_a_server_error() {
        for broken in [
            crate::firestore::s("2026-12-10T00:00:00Z"),
            serde_json::json!({ "timestampValue": "2026-12" }),
            serde_json::json!({ "timestampValue": "xxxx-12-10T00:00:00Z" }),
        ] {
            let fs = fs_with_the_account().await;
            fs.update_field(
                "accounts",
                "user@example.com",
                crate::registration::SIGNED_OUT_BEFORE,
                broken.clone(),
            )
            .await
            .unwrap();
            let p = provider().with_firestore(fs);
            p.store.save_code(base_code("C1", "rp")).await.unwrap();
            let r = AuthorizationCodeGrant
                .handle(
                    &p,
                    &client("rp"),
                    &form(&[("code", "C1"), ("redirect_uri", "https://rp/cb")]),
                    None,
                )
                .await;
            assert!(
                matches!(r, Err(OAuthError::ServerError(_))),
                "{broken}: {:?}",
                r.err()
            );
        }
    }

    // B-4: ローテーション後の新 RT は同じ family_id を継承する。
    #[tokio::test]
    async fn refresh_rotation_inherits_family() {
        let p = provider();
        let c = client("public-app");
        p.store
            .save_refresh_token(rt_bound(
                "RT1",
                "public-app",
                "openid offline_access",
                "KEY-A",
            ))
            .await
            .unwrap();
        let fam = p
            .store
            .get_refresh_token("RT1")
            .await
            .unwrap()
            .unwrap()
            .family_id;
        let r = RefreshTokenGrant
            .handle(
                &p,
                &c,
                &form(&[("refresh_token", "RT1")]),
                Some("KEY-A".into()),
            )
            .await
            .unwrap();
        let rt2 = r.refresh_token.unwrap();
        assert_eq!(
            p.store
                .get_refresh_token(&rt2)
                .await
                .unwrap()
                .unwrap()
                .family_id,
            fam
        );
    }

    #[tokio::test]
    async fn refresh_rotates_and_reuse_rejected() {
        let p = provider();
        let c = client("rp");
        p.store
            .save_refresh_token(rt_bound("RT1", "rp", "openid offline_access", "KEY-A"))
            .await
            .unwrap();
        let f = form(&[("refresh_token", "RT1")]);
        let r = RefreshTokenGrant
            .handle(&p, &c, &f, Some("KEY-A".into()))
            .await
            .unwrap();
        assert!(r.refresh_token.is_some());
        assert_ne!(r.refresh_token.as_deref(), Some("RT1")); // ローテーション
        assert!(matches!(
            RefreshTokenGrant
                .handle(&p, &c, &f, Some("KEY-A".into()))
                .await,
            Err(OAuthError::InvalidGrant(_))
        )); // 旧 RT 再利用は拒否
    }

    #[tokio::test]
    async fn refresh_scope_widening_rejected_narrowing_ok() {
        let p = provider();
        let c = client("rp");
        p.store
            .save_refresh_token(rt_bound("RT1", "rp", "openid profile", "KEY-A"))
            .await
            .unwrap();
        let widen = form(&[("refresh_token", "RT1"), ("scope", "openid profile email")]);
        assert!(matches!(
            RefreshTokenGrant
                .handle(&p, &c, &widen, Some("KEY-A".into()))
                .await,
            Err(OAuthError::InvalidScope(_))
        ));
        p.store
            .save_refresh_token(rt_bound("RT2", "rp", "openid profile", "KEY-A"))
            .await
            .unwrap();
        let narrow = form(&[("refresh_token", "RT2"), ("scope", "openid")]);
        let r = RefreshTokenGrant
            .handle(&p, &c, &narrow, Some("KEY-A".into()))
            .await
            .unwrap();
        assert_eq!(r.scope, "openid");
    }

    // 元の scope に無い ciba:approve は refresh で足せない。断ったときは RT を使わせない。
    #[tokio::test]
    async fn refresh_cannot_add_the_approve_scope() {
        let p = provider();
        let c = client("rp");
        for (i, scope) in [
            "openid offline_access ciba:approve",
            "ciba:approve",
            "openid\tciba:approve",
        ]
        .iter()
        .enumerate()
        {
            let rt = format!("RTA{i}");
            p.store
                .save_refresh_token(rt_bound(&rt, "rp", "openid offline_access", "KEY-A"))
                .await
                .unwrap();
            let f = form(&[("refresh_token", rt.as_str()), ("scope", scope)]);
            assert!(
                matches!(
                    RefreshTokenGrant
                        .handle(&p, &c, &f, Some("KEY-A".into()))
                        .await,
                    Err(OAuthError::InvalidScope(_))
                ),
                "{scope}"
            );
            assert!(
                !p.store.get_refresh_token(&rt).await.unwrap().unwrap().used,
                "{scope}"
            );
        }
    }

    // ===== CIBA grant 統合テスト（MemoryCibaStore 注入）=====
    // grant ロジックが store を正しく使うことを検証する。Firestore の updateTime CAS
    // 自体の検証ではない（そこはコードレビュー担保 / MemoryCibaStore の単体テストで補強）。
    use crate::ciba::{CibaStatus, CibaStore, MemoryCibaStore};

    async fn seed_ciba(status: CibaStatus) -> (Provider, String) {
        let store = std::sync::Arc::new(MemoryCibaStore::default());
        let id = store
            .create("rp", "user@example.com", "openid", "msg", None)
            .await
            .unwrap();
        if status != CibaStatus::Pending {
            store
                .transition_if_pending(id.as_str(), status)
                .await
                .unwrap();
        }
        let p = provider().with_ciba(store);
        (p, id.0)
    }

    #[tokio::test]
    async fn ciba_pending_returns_authorization_pending() {
        let (p, id) = seed_ciba(CibaStatus::Pending).await;
        let f = form(&[("auth_req_id", &id)]);
        assert!(matches!(
            CibaGrant.handle(&p, &client("rp"), &f, None).await,
            Err(OAuthError::AuthorizationPending(_))
        ));
    }

    #[tokio::test]
    async fn ciba_denied_returns_access_denied() {
        let (p, id) = seed_ciba(CibaStatus::Denied).await;
        let f = form(&[("auth_req_id", &id)]);
        assert!(matches!(
            CibaGrant.handle(&p, &client("rp"), &f, None).await,
            Err(OAuthError::AccessDenied(_))
        ));
    }

    #[tokio::test]
    async fn ciba_token_carries_the_mandate_stored_with_the_request() {
        let store = std::sync::Arc::new(MemoryCibaStore::default());
        let mandate = r#"[{"type":"payment_initiation","amount":"100"}]"#;
        let id = store
            .create("rp", "user@example.com", "openid", "msg", Some(mandate))
            .await
            .unwrap();
        store
            .transition_if_pending(id.as_str(), CibaStatus::Approved)
            .await
            .unwrap();
        let p = provider().with_ciba(store);
        let f = form(&[("auth_req_id", id.as_str())]);
        let r = CibaGrant.handle(&p, &client("rp"), &f, None).await.unwrap();
        let want: serde_json::Value = serde_json::from_str(mandate).unwrap();
        assert_eq!(r.authorization_details, Some(want));
        let at = p
            .store
            .get_access_token(&r.access_token)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(at.authorization_details.as_deref(), Some(mandate));
    }

    mod authorization_code {
        use super::*;
        use crate::grant_handler_contract::{Issuer, REDIRECT_URI, now};

        /// PKCE（S256）つきの code を保存する。form は code・redirect_uri・code_verifier。
        struct Codes(AuthorizationCodeGrant);
        #[async_trait]
        impl Issuer for Codes {
            fn grant(&self) -> &dyn GrantHandler {
                &self.0
            }
            async fn issue(
                &self,
                p: &Provider,
                client: &Client,
                account: &str,
            ) -> HashMap<String, String> {
                let code = opaque();
                let verifier = format!("verifier-{}", opaque());
                p.store
                    .save_code(AuthorizationCode {
                        code: code.clone(),
                        client_id: client.client_id.clone(),
                        account_id: account.into(),
                        redirect_uri: REDIRECT_URI.into(),
                        scope: "openid".into(),
                        nonce: None,
                        code_challenge: Some(b64url(Sha256::digest(verifier.as_bytes()))),
                        code_challenge_method: Some("S256".into()),
                        auth_time: now(),
                        acr: None,
                        dpop_jkt: None,
                        resource: None,
                        expires_at: now() + 60,
                    })
                    .await
                    .unwrap();
                form(&[
                    ("grant_type", "authorization_code"),
                    ("code", &code),
                    ("redirect_uri", REDIRECT_URI),
                    ("code_verifier", &verifier),
                ])
            }
        }

        async fn issuer() -> Codes {
            Codes(AuthorizationCodeGrant)
        }
        crate::grant_handler_contract::grant_handler_contract_tests!(issuer);
    }

    mod refresh_token {
        use super::*;
        use crate::grant_handler_contract::{Issuer, now};

        /// 鍵に束縛していない refresh token を保存する（confidential client の通常の経路）。form は refresh_token。
        struct Refreshes(RefreshTokenGrant);
        #[async_trait]
        impl Issuer for Refreshes {
            fn grant(&self) -> &dyn GrantHandler {
                &self.0
            }
            async fn issue(
                &self,
                p: &Provider,
                client: &Client,
                account: &str,
            ) -> HashMap<String, String> {
                let token = opaque();
                p.store
                    .save_refresh_token(RefreshToken {
                        token: token.clone(),
                        client_id: client.client_id.clone(),
                        account_id: account.into(),
                        scope: "openid offline_access".into(),
                        resource: None,
                        jkt: None,
                        acr: None,
                        auth_time: Some(now()),
                        family_id: opaque(),
                        used: false,
                        replaced_by: None,
                    })
                    .await
                    .unwrap();
                form(&[("grant_type", "refresh_token"), ("refresh_token", &token)])
            }
        }

        async fn issuer() -> Refreshes {
            Refreshes(RefreshTokenGrant)
        }
        crate::grant_handler_contract::grant_handler_contract_tests!(issuer);
    }

    mod ciba {
        use super::*;
        use crate::grant_handler_contract::Issuer;

        /// 承認済みの CIBA の要求を作る。form は auth_req_id。
        struct Approvals(CibaGrant);
        #[async_trait]
        impl Issuer for Approvals {
            fn grant(&self) -> &dyn GrantHandler {
                &self.0
            }
            async fn issue(
                &self,
                p: &Provider,
                client: &Client,
                account: &str,
            ) -> HashMap<String, String> {
                let id = p
                    .ciba
                    .create(&client.client_id, account, "openid", "msg", None)
                    .await
                    .unwrap();
                p.ciba
                    .transition_if_pending(id.as_str(), CibaStatus::Approved)
                    .await
                    .unwrap();
                form(&[
                    ("grant_type", "urn:openid:params:grant-type:ciba"),
                    ("auth_req_id", id.as_str()),
                ])
            }
        }

        async fn issuer() -> Approvals {
            Approvals(CibaGrant)
        }
        crate::grant_handler_contract::grant_handler_contract_tests!(issuer);
    }
}
