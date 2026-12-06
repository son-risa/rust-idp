use super::*;

/* ===== メール確認つきユーザー登録 ===== */

fn page(lang: Lang, title: &str, body: &str) -> Html<String> {
    let html = format!(
        r#"<!doctype html><html lang="__LANG__"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>body{{font-family:-apple-system,sans-serif;max-width:400px;margin:48px auto;padding:0 16px;line-height:1.7}}
input{{display:block;width:100%;box-sizing:border-box;padding:10px;margin:8px 0;font-size:16px}}
button{{width:100%;padding:12px;font-size:16px;background:#3367d6;color:#fff;border:0;border-radius:6px}}</style>
</head><body>{body}</body></html>"#
    );
    Html(localize(&html, lang))
}

#[derive(serde::Deserialize, Default)]
pub(super) struct SignupQuery {
    /// ログイン画面から来たときの interaction。送信で token の文書に移す（確かめるのは送信時）。
    #[serde(default)]
    uid: String,
}

pub(super) async fn register_form(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Query(q): Query<SignupQuery>,
) -> Html<String> {
    let action = p.path("/signup");
    let uid: String = q
        .uid
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect();
    let back = if uid.is_empty() {
        String::new()
    } else {
        format!(
            r#"<p><a href="{}">[[Back to sign in]]</a></p>"#,
            p.path(&format!("/login/{uid}"))
        )
    };
    page(
        Lang::from_headers(&headers),
        "[[Sign up]]",
        &format!(
            r#"<h1>[[Create an account]]</h1><p>[[We will send a confirmation link to your email address.]]</p>
<form method="post" action="{action}">
<input name="email" type="email" placeholder="[[Email address]]" autocomplete="email" autofocus>
<input type="hidden" name="uid" value="{uid}">
<button type="submit">[[Send confirmation email]]</button></form>{back}"#
        ),
    )
}

#[derive(serde::Deserialize)]
pub(super) struct RegisterForm {
    email: String,
    #[serde(default)]
    uid: String,
}

/// メール確認チャレンジを作り確認メールを送る。Web フォーム/ネイティブ JSON 共通。
/// `lang` はブラウザのフォームから来たときだけ Some。ネイティブの JSON API は None（両言語で送る）。
pub(super) async fn issue_register_email(
    p: &Provider,
    fs: &dyn crate::document_store::DocumentStore,
    email: &str,
    ip: &str,
    lang: Option<Lang>,
    from: &crate::registration::CameFrom,
) -> Result<(), String> {
    if !email.contains('@') || email.len() > 254 {
        return Err("invalid email".into());
    }
    // レート制限: 同一アドレスへの連発・同一 IP からの大量送信を抑止
    // （メール爆撃 / 正規ドメイン発フィッシング / 送信枠浪費の対策）。
    // IP を先に見る: IP で断る要求が、そのアドレスの枠を使い切らないように。
    // 数えられなければ（保存先の障害）通さない。
    if !p.register_ip_rate.check_and_record(fs, "ip", ip).await?
        || !p.register_rate.check_and_record(fs, "email", email).await?
    {
        return Err("rate_limited".into());
    }
    match crate::registration::has_passkey(fs, email).await? {
        true => {
            if super::recover::recovery_for(fs, email).await? == super::recover::Recovery::Allowed {
                let token =
                    crate::registration::create_recovery_challenge_from(fs, email, from).await?;
                let url = format!("{}{}?t={}", p.origin(), p.path("/recover"), token);
                if let Err(e) = p.mailer.send_recovery(email, &url, lang).await {
                    tracing::error!("send_recovery failed: {e}");
                }
            } else {
                let _ = p.mailer.send_already_registered(email, lang).await;
            }
        }
        false => {
            let token = crate::registration::create_email_challenge_from(fs, email, from).await?;
            // RP のログインから来た人は Web で登録を済ませて RP に戻る。/r は iPhone で APPLE_APP_ID のアプリ（universal link）に取られる。
            let url = if from.uid.is_empty() {
                format!("{}/r?t={}", p.origin(), token)
            } else {
                format!("{}{}?token={}", p.origin(), p.path("/signup/verify"), token)
            };
            if let Err(e) = p.mailer.send_verification(email, &url, lang).await {
                tracing::error!("send_verification failed: {e}");
            }
        }
    }
    Ok(())
}

pub(super) async fn register_submit(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Form(form): Form<RegisterForm>,
) -> Response {
    let email = form.email.trim().to_lowercase();
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => {
            return plain_error(&localize(
                "[[Something went wrong. Please try again.]]",
                Lang::from_headers(&headers),
            ));
        }
    };
    let lang = Lang::from_headers(&headers);
    let from = super::came_from(&p, &jar, &form.uid).await;
    match issue_register_email(&p, fs, &email, &client_ip(&headers), Some(lang), &from).await {
        Ok(()) => page(
            lang,
            "[[Sent]]",
            "<h1>[[Confirmation email sent]]</h1><p>[[Open the link in the email and create a passkey to finish signing up (the link expires in 30 minutes).]]</p>",
        )
        .into_response(),
        Err(e) if e == "invalid email" => plain_error(&localize("[[Enter a valid email address.]]", lang)),
        Err(e) if e == "rate_limited" => (
            StatusCode::TOO_MANY_REQUESTS,
            localize("[[Too many requests. Please try again later.]]", lang),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("register_submit: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                localize("[[Something went wrong. Please try again.]]", lang),
            )
                .into_response()
        }
    }
}

/* ネイティブアプリ向け JSON 登録 API（Web の HTML フローと同じ Firestore を共有） */

#[derive(serde::Deserialize)]
pub(super) struct EmailChallengeReq {
    email: String,
}

pub(super) async fn register_email_challenge(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Json(req): Json<EmailChallengeReq>,
) -> Response {
    let email = req.email.trim().to_lowercase();
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    match issue_register_email(
        &p,
        fs,
        &email,
        &client_ip(&headers),
        None,
        &Default::default(),
    )
    .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) if e == "invalid email" => {
            (StatusCode::BAD_REQUEST, "invalid email").into_response()
        }
        Err(e) if e == "rate_limited" => {
            (StatusCode::TOO_MANY_REQUESTS, "rate limited").into_response()
        }
        Err(e) => {
            tracing::error!("email-challenge: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct VerifyEmailReq {
    token: String,
}

/// メール確認 token を検証して email を返す（token は消費せず passkey-verify で消費）。
pub(super) async fn register_verify_email(
    State(p): State<Arc<Provider>>,
    Json(req): Json<VerifyEmailReq>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    match crate::registration::peek_email_challenge(fs, &req.token).await {
        Ok(Some(email)) => match crate::registration::has_passkey(fs, &email).await {
            Ok(true) => (StatusCode::CONFLICT, "already registered").into_response(),
            _ => Json(serde_json::json!({ "email": email, "verified_token": req.token }))
                .into_response(),
        },
        Ok(None) => (StatusCode::BAD_REQUEST, "invalid or expired token").into_response(),
        Err(e) => {
            tracing::error!("verify-email: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

/// passkey 作成（ブラウザ）ページ。メールリンク /r と /signup/verify で共用。
/// iPhone は AASA(Universal Link)でアプリが横取りするため通常この HTML は出ず、
/// PC/Mac やアプリ未対応端末ではこのページでブラウザ passkey 登録を完結できる。
/// `invite_return` が Some なら招待の着地: 端末を問わず Web で登録し、成功したら戻り先へ移る。
/// script の openApp: iOS=カスタムスキーム / Android=intent URL（fallback付き）。Web で続けるボタンは初めから出す。
/// target はリンクの宛先。分かれば見出しの下に出す（ログインしていない人にも、誰のパスキーを作るかを見せる）。
/// current は、このブラウザが別のアカウントでログイン中のときのそのアドレス。
fn passkey_register_page(
    p: &Provider,
    lang: Lang,
    token: &str,
    invite_return: Option<&str>,
    web_only: bool,
    target: Option<&str>,
    current: Option<String>,
) -> Html<String> {
    let token: String = token
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    // UA 判別: モバイル(iOS/Android)はアプリ起動を一次手段に、デスクトップは Web のみ。
    // 自動で navigator.credentials.create を発火させない（ユーザーの明示クリックを要求）。
    let body = r##"<!doctype html><html lang="__LANG__"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>[[Passkey registration]]</title>
<style>body{font-family:-apple-system,sans-serif;max-width:380px;margin:40px auto;padding:0 16px;color:#222}
h1{font-size:20px;margin:0 0 8px}p{font-size:14px;line-height:1.6}
button,.btn{display:block;width:100%;padding:13px;margin-top:12px;font-size:16px;border:0;border-radius:8px;cursor:pointer;text-align:center;text-decoration:none;box-sizing:border-box}
.primary{background:#3367d6;color:#fff}.secondary{background:#f1f3f4;color:#3367d6}
.small{font-size:12px;color:#5f6368;margin-top:8px}
#msg{font-size:14px;margin-top:14px;min-height:1.4em}#fallback{margin-top:16px}
label{display:block;font-size:14px;margin-top:12px}input{display:block;width:100%;box-sizing:border-box;padding:10px;margin-top:4px;font-size:16px}</style></head><body>
__SWITCH__<div id="main" __MAIN_HIDDEN__><h1>[[Create a passkey]]</h1>
__TARGET__<label for="nm" id="nml">[[Name]]</label>
<input id="nm" autocomplete="name" maxlength="80">
<p class="small" id="ioshint" hidden>[[On iPhone, choose “Passwords” (iCloud) when asked where to save the passkey. A passkey saved in Google Password Manager may ask for a PIN at sign-in.]]</p>
<div id="mobile" hidden>
 <p>[[Register securely with the {app} app.]]</p>
 <button class="primary" onclick="openApp()">[[Open in the app]]</button>
 <p class="small">[[If the app is installed, it opens automatically. If it does not, continue on the web with the button below.]]</p>
 <p class="small">[[If you open the app, the name above is not saved. It is saved if you continue on the web.]]</p>
 <div id="fallback">
  <button class="secondary" onclick="reg()">[[Continue on the web]]</button>
  <p class="small">[[It is created as a synced passkey (for example in iCloud Keychain).]]</p>
 </div>
</div>
<div id="desktop" hidden>
 <p>[[Create a passkey with this device (for example with biometrics) to finish signing up.]]</p>
 <button class="primary" onclick="reg()">[[Create a passkey and sign up]]</button>
</div>
<p id="msg"></p></div>
<script>
__WEBAUTHN_JS__
__SERVER_ERROR_JS__
const TOKEN="__TOKEN__",OPT="__OPT__",VER="__VER__",ACCOUNT="__ACCOUNT__",AFTER=__AFTER__,NAME_REQUIRED=!!AFTER,WEB_ONLY=__WEB_ONLY__;
const APP_SCHEME=__APP_SCHEME__,APP_PACKAGE=__APP_PACKAGE__,MAGIC=__MAGIC__;
document.getElementById('nml').textContent=NAME_REQUIRED?'[[Name (required)]]':'[[Name (optional)]]';
const ua=navigator.userAgent;
const isAndroid=/Android/i.test(ua);
const isIOS=/iPad|iPhone|iPod/i.test(ua)||(/(Macintosh).*Mobile/i.test(ua));
document.getElementById((!AFTER&&!WEB_ONLY&&(isAndroid||isIOS))?'mobile':'desktop').hidden=false;
document.getElementById('ioshint').hidden=!isIOS;
function openApp(){
 const url=isAndroid
  ?('intent://magic?t='+TOKEN+'#Intent;scheme='+APP_SCHEME+';package='+APP_PACKAGE+';S.browser_fallback_url='+encodeURIComponent(MAGIC+'?t='+TOKEN)+';end')
  :(APP_SCHEME+'://magic?t='+TOKEN);
 location.href=url;
}
async function reg(){
 const msg=document.getElementById('msg');
 const nm=document.getElementById('nm').value.trim();
 if(NAME_REQUIRED&&!nm){msg.textContent='[[Enter your name]]';return;}
 msg.textContent='[[Working…]]';
 try{
  const r=await fetch(OPT,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({token:TOKEN})});
  if(!r.ok){msg.textContent=await errorText(r);return;}
  const o=await r.json();
  const cred=await navigator.credentials.create({publicKey:{challenge:b64ToBuf(o.challenge),rp:o.rp,user:{id:b64ToBuf(o.user.id),name:o.user.name,displayName:o.user.displayName},pubKeyCredParams:o.pubKeyCredParams,authenticatorSelection:o.authenticatorSelection,attestation:o.attestation,timeout:o.timeout,excludeCredentials:(o.excludeCredentials||[]).map(c=>({type:'public-key',id:b64ToBuf(c.id)}))}});
  const body={token:TOKEN,response:{clientDataJSON:bufToB64(cred.response.clientDataJSON),attestationObject:bufToB64(cred.response.attestationObject)}};
  if(nm)body.name=nm;
  const v=await fetch(VER,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});
  if(!v.ok){msg.textContent=await errorText(v);return;}
  const res=await v.json();
  if(isIOS&&res.gpm){
   const link=(href,text)=>{const a=document.createElement('a');a.href=href;a.textContent=text;const p=document.createElement('p');p.append(a);return p;};
   msg.textContent='[[Registration complete. This passkey was saved in Google Password Manager, which may ask for a PIN at sign-in. We recommend also saving a passkey in Passwords (iCloud).]]';
   msg.append(link(ACCOUNT,'[[Add a passkey in Passwords]]'),link(AFTER||res.redirect,'[[Continue]]'));
   return;
  }
  if(AFTER){msg.textContent='[[Registration complete. Taking you to sign in…]]';location.href=AFTER;return;}
  if(res.resume){msg.textContent='[[Registration complete. Taking you to sign in…]]';location.href=res.redirect;return;}
  msg.textContent='[[Registration complete.]] ';
  const a=document.createElement('a');a.href=res.redirect;a.textContent='[[Continue]]';msg.append(a);
 }catch(e){msg.textContent=passkeyErrorText(e);}
}
</script></body></html>"##;
    let body = body
        .replace("__SERVER_ERROR_JS__", SERVER_ERROR_JS)
        .replace(
            "__SWITCH__",
            if current.is_some() {
                super::SWITCH_NOTICE
            } else {
                ""
            },
        )
        .replace(
            "__MAIN_HIDDEN__",
            if current.is_some() { "hidden" } else { "" },
        )
        .replace(
            "__TARGET__",
            if target.is_some() {
                "<p>{target}</p>\n"
            } else {
                ""
            },
        );
    // アプリが設定されていなければ、モバイルでも Web で登録する。
    let app = p.mobile_app.as_ref();
    let web_only = web_only || app.is_none();
    let html = localize(&body, lang)
        .replace(
            "{app}",
            &super::admin::esc(app.map_or("", |a| a.name.as_str())),
        )
        .replace(
            "__APP_SCHEME__",
            &js_string_literal(app.map_or("", |a| a.scheme.as_str())),
        )
        .replace(
            "__APP_PACKAGE__",
            &js_string_literal(app.map_or("", |a| a.android_package.as_str())),
        )
        .replace(
            "__MAGIC__",
            &js_string_literal(&format!("{}/r", p.origin())),
        )
        .replace("__WEBAUTHN_JS__", WEBAUTHN_JS)
        .replace("__TOKEN__", &token)
        .replace("__OPT__", &p.path("/signup/passkey/options"))
        .replace("__VER__", &p.path("/signup/passkey/verify"))
        .replace("__ACCOUNT__", &p.path("/account"))
        .replace("__AFTER__", &js_string_literal(invite_return.unwrap_or("")))
        .replace("__WEB_ONLY__", if web_only { "true" } else { "false" });
    Html(super::fill_switch_notice(
        html,
        current.as_deref().unwrap_or(""),
        target.unwrap_or(""),
    ))
}

/// `<script>` に埋め込む JS の文字列リテラル。JSON の文字列表現に、`</script>` を閉じさせない `<` の退避を足す。
fn js_string_literal(s: &str) -> String {
    serde_json::Value::String(s.to_string())
        .to_string()
        .replace('<', "\\u003c")
}

/// メールリンク /r?t= の着地。iPhone は AASA でアプリ起動、PC/Mac はブラウザ登録。
#[derive(serde::Deserialize)]
pub(super) struct MagicQuery {
    #[serde(default)]
    t: String,
}

pub(super) async fn magic_redirect(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Query(q): Query<MagicQuery>,
) -> Response {
    link_landing(&p, &jar, Lang::from_headers(&headers), &q.t, false).await
}

/// IdP の host が Cloud Run へ直結（Firebase Hosting を経由しない）ため AASA を
/// ここで返す。applinks=Universal Link(/r でアプリ起動)、webcredentials=ネイティブ passkey。
/// passkey の RP ID は IdP の host なので、この IdP で passkey を使うアプリはどれも
/// webcredentials に載る必要がある。applinks に載るのは登録の画面が渡すアプリだけ。
/// アプリが 1 つも設定されていなければ 404。
pub(super) async fn apple_app_site_association(State(p): State<Arc<Provider>>) -> Response {
    let mut apps: Vec<&str> = p
        .mobile_app
        .iter()
        .map(|a| a.apple_app_id.as_str())
        .collect();
    for id in &p.passkey_apple_app_ids {
        if !apps.contains(&id.as_str()) {
            apps.push(id);
        }
    }
    if apps.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let details: Vec<_> = p
        .mobile_app
        .iter()
        .map(|a| serde_json::json!({"appID": a.apple_app_id, "paths": ["/r", "/r?*"]}))
        .collect();
    Json(serde_json::json!({
        "applinks": {"apps": [], "details": details},
        "webcredentials": {"apps": apps},
    }))
    .into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct VerifyQuery {
    #[serde(default)]
    token: String,
}

/// Web フォーム経由（/signup/verify?token=）の着地点。
pub(super) async fn verify_form(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Query(q): Query<VerifyQuery>,
) -> Response {
    // ログイン画面から始めた登録のリンク。アプリへ移すと元のログインに戻れないので Web だけで済ませる。
    link_landing(&p, &jar, Lang::from_headers(&headers), &q.token, true).await
}

/// メールのリンクが途中で切れて token が無いときは、登録画面を出さずにその旨を伝える。
async fn link_landing(
    p: &Provider,
    jar: &CookieJar,
    lang: Lang,
    token: &str,
    web_only: bool,
) -> Response {
    if token.is_empty() {
        return plain_error(&localize(
            "[[This link is incomplete. Please open the link in the email again.]]",
            lang,
        ));
    }
    let target = match p.docs.as_deref() {
        Some(fs) => crate::registration::peek_email_challenge(fs, token)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!("peek_email_challenge: {e}");
                None
            }),
        None => None,
    };
    let current = match &target {
        Some(t) => match super::signed_in_as_other(p, jar, t).await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("link_landing: signed_in_as_other: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        },
        None => None,
    };
    passkey_register_page(p, lang, token, None, web_only, target.as_deref(), current)
        .into_response()
}

/* ===== 招待（RP が発行を頼む、確認メール不要の登録リンク） ===== */

/// `scheme://host[:port]`。https か、http の localhost に限る。
fn url_origin(u: &str) -> Option<String> {
    let (scheme, rest) = u.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    if host.is_empty() || host.contains('@') {
        return None;
    }
    let hostname = host.split(':').next().unwrap_or(host);
    match scheme {
        "https" => Some(format!("https://{host}")),
        "http" if hostname == "localhost" || hostname == "127.0.0.1" => {
            Some(format!("http://{host}"))
        }
        _ => None,
    }
}

/// 戻り先は、その client の redirect_uri と同じ origin の下に限る（オープンリダイレクト防止）。
fn return_to_allowed(client: &crate::model::Client, return_to: &str) -> bool {
    if return_to.len() > 2000
        || return_to
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "\\\"'<>`".contains(c))
    {
        return false;
    }
    let Some(origin) = url_origin(return_to) else {
        return false;
    };
    let under_origin = return_to == origin || return_to.starts_with(&format!("{origin}/"));
    under_origin
        && client
            .redirect_uris
            .iter()
            .any(|r| url_origin(r).as_deref() == Some(origin.as_str()))
}

/// POST /invites（form: email, return_to ＋ confidential client の認証）。
/// 招待の登録リンクを発行して返す。メールは RP が自分の文面で送る。
/// 既に登録済みのアドレスにはリンクを作らず `registered` を返す（passkey の上書きを招待で起こさない）。
pub(super) async fn invite_create(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    let (client, email) = match authorize_invite_client(&p, &headers, &form, "invite_denied").await
    {
        Ok(x) => x,
        Err(r) => return r,
    };
    let return_to = form.get("return_to").cloned().unwrap_or_default();
    if !return_to_allowed(&client, &return_to) {
        return plain_error("return_to must be under a registered redirect_uri origin");
    }
    match crate::registration::get_account(fs, &email).await {
        Ok(Some(a)) if a.disabled => {
            tracing::info!(event = "invite_account_disabled", client_id = %client.client_id);
            return Json(serde_json::json!({ "status": "disabled" })).into_response();
        }
        // passkey を全部消したアカウントには、登録し直す招待を出せる（同じ accountId のまま）。
        Ok(Some(a)) if a.account_id.is_empty() => {
            tracing::info!(event = "invite_already_registered", client_id = %client.client_id);
            return Json(serde_json::json!({ "status": "registered" })).into_response();
        }
        Ok(Some(a)) => match crate::registration::list_credentials(fs, &a).await {
            Ok(c) if c.is_empty() => {}
            Ok(_) => {
                tracing::info!(event = "invite_already_registered", client_id = %client.client_id);
                return Json(serde_json::json!({ "status": "registered" })).into_response();
            }
            Err(e) => {
                tracing::error!("invite list_credentials: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        },
        Ok(None) => {}
        Err(e) => {
            tracing::error!("invite get_account: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    match crate::registration::create_invite_challenge(fs, &email, &return_to).await {
        Ok(token) => {
            tracing::info!(event = "invite_created", client_id = %client.client_id);
            (
                StatusCode::CREATED,
                Json(serde_json::json!({
                    "status": "invited",
                    "url": format!("{}{}?t={}", p.origin(), p.path("/invite"), token),
                })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("create_invite_challenge: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response()
        }
    }
}

/// 招待を許した confidential client だけを通し、正規化した email と組で返す。
async fn authorize_invite_client(
    p: &Arc<Provider>,
    headers: &HeaderMap,
    form: &HashMap<String, String>,
    denied_event: &'static str,
) -> Result<(crate::model::Client, String), Response> {
    let client = authenticate_client(p, headers, form).await?;
    if client.is_public() || !p.invite_clients.iter().any(|id| id == &client.client_id) {
        tracing::warn!(event = denied_event, client_id = %client.client_id);
        return Err((StatusCode::FORBIDDEN, "client not allowed").into_response());
    }
    let email = form
        .get("email")
        .map_or_default(|e| e.trim().to_lowercase());
    if !email.contains('@') || email.len() > 254 {
        return Err(plain_error("invalid email"));
    }
    Ok((client, email))
}

/// POST /accounts/disable（form: email ＋ confidential client の認証）。
/// 招待を許した RP が、自分の側で消した利用者のアカウントを凍結する（戻せる。解除は管理画面）。
/// IdP の管理者は凍結しない（409 protected）。管理画面の守りを RP の秘密ひとつで越えさせないため。
pub(super) async fn account_disable(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    let (client, email) =
        match authorize_invite_client(&p, &headers, &form, "account_disable_denied").await {
            Ok(x) => x,
            Err(r) => return r,
        };
    match crate::registration::get_account(fs, &email).await {
        Ok(Some(account)) => match crate::admin_store::is_admin(fs, &account.account_id).await {
            Ok(true) => {
                tracing::warn!(event = "account_disable_protected", client_id = %client.client_id);
                return (
                    StatusCode::CONFLICT,
                    Json(serde_json::json!({ "status": "protected" })),
                )
                    .into_response();
            }
            Ok(false) => {}
            Err(e) => {
                tracing::error!("account_disable is_admin: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        },
        Ok(None) => {}
        Err(e) => {
            tracing::error!("account_disable get_account: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    }
    let actor = format!("client:{}", client.client_id);
    let status = match crate::account_admin::disable_account(fs, &*p.store, &actor, &email).await {
        Ok(crate::account_admin::DisableOutcome::Disabled(_)) => "disabled",
        Ok(crate::account_admin::DisableOutcome::AlreadyDisabled(_)) => "already_disabled",
        Ok(crate::account_admin::DisableOutcome::NotFound) => "not_found",
        Err(e @ crate::account_admin::OpError::AuditUnavailable(_)) => {
            tracing::error!("account_disable: {e}");
            return (StatusCode::SERVICE_UNAVAILABLE, "error").into_response();
        }
        Err(e) => {
            tracing::error!("account_disable: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    tracing::info!(event = "account_disable", client_id = %client.client_id, status);
    Json(serde_json::json!({ "status": status })).into_response()
}

/// GET /invite?t= 招待リンクの着地。アプリへの横取りを挟まず Web で passkey を作り、戻り先へ返す。
pub(super) async fn invite_page(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Query(q): Query<MagicQuery>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                localize("[[Something went wrong. Please try again.]]", lang),
            )
                .into_response();
        }
    };
    let (email, return_to) = match crate::registration::peek_invite(fs, &q.t).await {
        Ok(Some(t)) => t,
        Ok(None) => {
            return (
                StatusCode::BAD_REQUEST,
                page(
                    lang,
                    "[[Invitation expired]]",
                    "<h1>[[This invitation cannot be used]]</h1><p>[[It has expired or has already been used. Ask the person who invited you to send it again.]]</p>",
                ),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("peek_invite: {e}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                localize("[[Something went wrong. Please try again.]]", lang),
            )
                .into_response();
        }
    };
    if matches!(crate::registration::has_passkey(fs, &email).await, Ok(true)) {
        return Redirect::to(&return_to).into_response();
    }
    let current = match super::signed_in_as_other(&p, &jar, &email).await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("invite_page: signed_in_as_other: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    passkey_register_page(
        &p,
        lang,
        &q.t,
        Some(&return_to),
        false,
        Some(&email),
        current,
    )
    .into_response()
}

/// 登録の token（招待を含む）は、宛先が既に登録済みなら使わせない。確認のメールが複数残っていても、
/// 登録の後に残りの token で、通知も失効も無しに passkey を足せないようにする。
async fn refuse_token_for_registered(
    fs: &dyn crate::document_store::DocumentStore,
    token: &str,
) -> Option<Response> {
    let email = match crate::registration::peek_email_challenge(fs, token).await {
        Ok(Some(email)) => email,
        Ok(None) => return None,
        Err(e) => {
            tracing::error!("peek_email_challenge: {e}");
            return Some((StatusCode::INTERNAL_SERVER_ERROR, "error").into_response());
        }
    };
    match crate::registration::has_passkey(fs, &email).await {
        Ok(false) => None,
        Ok(true) => Some((StatusCode::CONFLICT, "already registered").into_response()),
        Err(e) => {
            tracing::error!("register token has_passkey: {e}");
            Some((StatusCode::INTERNAL_SERVER_ERROR, "error").into_response())
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct RegPkOptionsReq {
    token: String,
}

pub(super) async fn register_passkey_options(
    State(p): State<Arc<Provider>>,
    Json(req): Json<RegPkOptionsReq>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    if let Some(r) = refuse_token_for_registered(fs, &req.token).await {
        return r;
    }
    let email = match crate::registration::peek_email_challenge(fs, &req.token).await {
        Ok(Some(e)) => e,
        Ok(None) => return (StatusCode::BAD_REQUEST, "invalid or expired token").into_response(),
        Err(e) => {
            tracing::error!("peek token: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    // アカウントが在れば（passkey を全部消して登録し直すとき）account_id を引き継ぎ、無ければ払い出す。
    // WebAuthn user.id は sub と同じ不透明な account_id にする（email を含めない）。
    let existing = match crate::registration::get_account(fs, &email).await {
        Ok(a) => a,
        Err(e) => {
            tracing::error!("register options get_account: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    let existing_creds = match &existing {
        Some(a) => match crate::registration::list_credentials(fs, a).await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("register options list_credentials: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        },
        None => vec![],
    };
    let account_id = existing
        .as_ref()
        .map(|a| a.account_id.clone())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let challenge = match crate::registration::create_webauthn_challenge(
        fs,
        &email,
        crate::registration::ChallengeKind::Reg,
        "",
        &account_id,
    )
    .await
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("create challenge: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    Json(creation_options(
        &p,
        &challenge,
        &account_id,
        &email,
        &existing_creds,
    ))
    .into_response()
}

/// navigator.credentials.create に渡す options。登録と、ログイン後の passkey の追加で同じものを使う。
/// WebAuthn user.id は sub と同じ不透明な account_id にする（email を含めない）。
pub(super) fn creation_options(
    p: &Provider,
    challenge: &str,
    account_id: &str,
    email: &str,
    existing: &[crate::registration::Credential],
) -> serde_json::Value {
    let exclude: Vec<serde_json::Value> = existing
        .iter()
        .map(|c| serde_json::json!({"type":"public-key","id":c.credential_id}))
        .collect();
    serde_json::json!({
        "challenge": challenge,
        "rp": { "id": p.rp_id(), "name": "rust-idp" },
        "user": {
            "id": crate::webauthn::b64e(account_id.as_bytes()),
            "name": email,
            "displayName": email,
        },
        "pubKeyCredParams": [{ "type": "public-key", "alg": -7 }],
        // requireResidentKey は WebAuthn 仕様では非推奨（residentKey に置換）だが、
        // Dart の passkeys パッケージ(AuthenticatorSelectionType)が非 null bool として
        // 要求するため明示する。"preferred" なので必須ではない＝false。
        "authenticatorSelection": { "requireResidentKey": false, "residentKey": "preferred", "userVerification": "preferred" },
        "attestation": "none",
        "timeout": 60000,
        "excludeCredentials": exclude,
    })
}

#[derive(serde::Deserialize)]
pub(super) struct RegResponse {
    #[serde(rename = "clientDataJSON")]
    pub(super) client_data_json: String,
    #[serde(rename = "attestationObject")]
    pub(super) attestation_object: String,
}

#[derive(serde::Deserialize)]
pub(super) struct RegVerifyReq {
    token: String,
    response: RegResponse,
    /// 登録と同時に保存する氏名（profiles の name）。招待の token では必須、通常の登録では任意。
    #[serde(default)]
    name: Option<String>,
}

pub(super) async fn register_passkey_verify(
    State(p): State<Arc<Provider>>,
    jar: CookieJar,
    Json(req): Json<RegVerifyReq>,
) -> Response {
    let fs = match p.docs.as_deref() {
        Some(fs) => fs,
        None => return (StatusCode::SERVICE_UNAVAILABLE, "no firestore").into_response(),
    };
    if let Some(r) = refuse_token_for_registered(fs, &req.token).await {
        return r;
    }
    let name = match crate::registration::normalize_profile_value(req.name.as_deref().unwrap_or(""))
    {
        Ok(n) => n,
        Err(()) => return plain_error("invalid name"),
    };
    if name.is_none() {
        match crate::registration::peek_invite(fs, &req.token).await {
            Ok(Some(_)) => return plain_error("name required"),
            Ok(None) => {}
            Err(e) => {
                tracing::error!("peek_invite: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        }
    }
    let from = crate::registration::came_from(fs, &req.token).await;
    let email1 = match crate::registration::consume_email_challenge(fs, &req.token).await {
        Ok(Some(e)) => e,
        Ok(None) => return (StatusCode::BAD_REQUEST, "invalid or expired token").into_response(),
        Err(e) => {
            tracing::error!("consume email token: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    let challenge = match crate::webauthn::extract_challenge(&req.response.client_data_json) {
        Some(c) => c,
        None => return (StatusCode::BAD_REQUEST, "no challenge").into_response(),
    };
    let (email2, kind, ceremony_uid, account_id) =
        match crate::registration::consume_webauthn_challenge(fs, &challenge).await {
            Ok(Some(t)) => t,
            Ok(None) => {
                return (StatusCode::BAD_REQUEST, "challenge invalid/expired").into_response();
            }
            Err(e) => {
                tracing::error!("consume webauthn challenge: {e}");
                return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
            }
        };
    if kind != crate::registration::ChallengeKind::Reg
        || !ceremony_uid.is_empty()
        || email2 != email1
        || account_id.is_empty()
    {
        return (StatusCode::BAD_REQUEST, "challenge context mismatch").into_response();
    }
    let outcome = match crate::webauthn::verify_registration(
        &req.response.client_data_json,
        &req.response.attestation_object,
        &challenge,
        &p.origin(),
        &p.rp_id(),
    ) {
        Ok(o) => o,
        Err(e) => {
            tracing::warn!("webauthn reg failed: {e}");
            return (StatusCode::BAD_REQUEST, format!("registration failed: {e}")).into_response();
        }
    };
    // 既にあるアカウント（passkey を全部消された後の登録し直し）に足すときは、passkey の追加として記録する。
    // 新しいアカウントの最初の 1 本は登録そのもので、記録しない。
    let existing = match crate::registration::get_account(fs, &email1).await {
        Ok(a) => a.is_some_and(|a| a.account_id == account_id),
        Err(e) => {
            tracing::error!("register verify get_account: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
        }
    };
    let rec = if existing {
        match crate::audit_log::begin(
            fs,
            &account_id,
            "reregister_passkey",
            &account_id,
            &format!(
                "credential_id={} aaguid={}",
                outcome.credential_id, outcome.aaguid
            ),
        )
        .await
        {
            Ok(r) => Some(r),
            Err(e) => {
                tracing::error!("register verify: audit log unavailable, change refused: {e}");
                return (StatusCode::SERVICE_UNAVAILABLE, "error").into_response();
            }
        }
    } else {
        None
    };
    if let Err(e) = crate::registration::save_credential(fs, &email1, &account_id, &outcome).await {
        tracing::error!("save_credential: {e}");
        if let Some(rec) = rec {
            crate::audit_log::finish(fs, rec, crate::audit_log::Outcome::Failed, &e).await;
        }
        return (StatusCode::INTERNAL_SERVER_ERROR, "error").into_response();
    }
    if let Some(rec) = rec {
        crate::audit_log::finish(fs, rec, crate::audit_log::Outcome::Done, "").await;
        super::tell_passkey_added(&p, &email1, None);
    }
    if let Some(name) = name {
        let updates = HashMap::from([("name".to_string(), name)]);
        if let Err(e) = crate::registration::save_profile(fs, &account_id, &updates).await {
            tracing::error!("save_profile after registration: {e}");
        }
    }
    // 登録できたらログイン済みにする（メールの確認と passkey の作成で本人と確かめている）。
    // 戻った先の RP で passkey をもう一度押さずに済み、すぐ別の passkey を足せる。
    // 凍結を確かめられなかったときは張らない（/authorize のセッション利用は凍結を見ない）。
    let active =
        matches!(crate::registration::get_account(fs, &email1).await, Ok(Some(a)) if !a.disabled);
    let (jar, redirect) = if active {
        if let Some(old) = jar.get(SID_COOKIE).map(|c| c.value().to_string())
            && let Err(e) = p.store.delete_session(&old).await
        {
            return super::passkey_saved_sign_in_again(
                "register: delete old session",
                &e.to_string(),
            );
        }
        let redirect = super::continue_after_email(&p, &jar, &from, &account_id, false).await;
        match start_session(&p, jar, account_id, now()).await {
            Ok(jar) => (jar, redirect),
            Err(e) => {
                return super::passkey_saved_sign_in_again(
                    "register: start_session",
                    &e.to_string(),
                );
            }
        }
    } else {
        (jar, super::account_url(&p, &from.client_id, false))
    };
    // 元のログインの続きなら、画面はそのまま進む。
    let resume = redirect.contains("/authorize/resume");
    (
        StatusCode::CREATED,
        jar,
        Json(serde_json::json!({
            "ok": true,
            "redirect": redirect,
            "resume": resume,
            "gpm": outcome.aaguid == crate::webauthn::GOOGLE_PASSWORD_MANAGER,
        })),
    )
        .into_response()
}

#[cfg(all(test, feature = "gcp"))]
mod invite_tests {
    use super::*;
    use crate::fido::verify::FLAG_AT;
    use crate::fido::verify::FLAG_UP;
    use crate::fido::verify::test_support::*;
    use crate::firestore::fake_firestore;
    use crate::model::Client;
    use ciborium::value::Value as Cbor;
    use p256::ecdsa::SigningKey;
    use p256::elliptic_curve::Generate;

    const RP_ORIGIN: &str = "https://amate.example";

    fn rp_client(id: &str, auth: &str, secret: Option<&str>) -> Client {
        Client {
            client_id: id.into(),
            redirect_uris: vec![format!("{RP_ORIGIN}/auth/callback")],
            post_logout_redirect_uris: vec![],
            initiate_login_uri: None,
            token_endpoint_auth_method: auth.into(),
            client_secret: secret.map(crate::dcr::hash_token),
            grant_types: vec!["authorization_code".into()],
            dpop_bound: false,
            jwks: vec![],
            jwks_uri: None,
            require_par: false,
            require_pkce: false,
            id_token_signed_response_alg: None,
            scope: None,
        }
    }

    async fn provider(invite_clients: &[&str]) -> Arc<Provider> {
        // 2026-11-21 に一度だけ登録が 500 で落ち、原因の記録が無かった。落ちた試験の出力に error のログを残す。
        let _ = tracing_subscriber::fmt()
            .with_test_writer()
            .with_max_level(tracing::Level::WARN)
            .try_init();
        let (host, _state) = fake_firestore::spawn().await;
        let fs = Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        Arc::new(
            Provider::new("https://idp.example".to_string())
                .with_firestore(fs.clone())
                .with_store(Arc::new(crate::firestore_store::FirestoreStore::new(fs)))
                .with_client(rp_client("amate", "client_secret_basic", Some("s3cret")))
                .with_client(rp_client("other", "client_secret_basic", Some("s3cret")))
                .with_client(rp_client("public", "none", None))
                .with_invite_clients(invite_clients.iter().map(|s| s.to_string()).collect()),
        )
    }

    fn basic(id: &str, secret: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(
            header::AUTHORIZATION,
            format!("Basic {}", B64.encode(format!("{id}:{secret}")))
                .parse()
                .unwrap(),
        );
        h
    }

    fn form(pairs: &[(&str, &str)]) -> Form<HashMap<String, String>> {
        Form(
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
    }

    async fn body_json(resp: Response) -> serde_json::Value {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    async fn body_text(resp: Response) -> String {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8_lossy(&bytes).to_string()
    }

    async fn invite(
        p: &Arc<Provider>,
        headers: HeaderMap,
        email: &str,
        return_to: &str,
    ) -> Response {
        invite_create(
            State(p.clone()),
            headers,
            form(&[("email", email), ("return_to", return_to)]),
        )
        .await
    }

    fn token_of(url: &str) -> String {
        url.split("?t=").nth(1).unwrap().to_string()
    }

    async fn register_with_token(p: &Arc<Provider>, token: &str) -> StatusCode {
        register_named(p, token, Some("招待 太郎")).await
    }

    async fn register_named(p: &Arc<Provider>, token: &str, name: Option<&str>) -> StatusCode {
        let opts_req: RegPkOptionsReq =
            serde_json::from_value(serde_json::json!({ "token": token })).unwrap();
        let opts =
            body_json(register_passkey_options(State(p.clone()), Json(opts_req)).await).await;
        let challenge = opts["challenge"].as_str().unwrap();
        let key = SigningKey::generate();
        let (x, y) = ec_xy(&key);
        // credential id は登録ごとに変える（同じ id の登録は、別のアカウントのものとして断られる）。
        let cred_id = uuid::Uuid::new_v4();
        let acd = attested_cred_data(cred_id.as_bytes(), &cose_es256(&x, &y));
        let att = Cbor::Map(vec![
            (Cbor::Text("fmt".into()), Cbor::Text("none".into())),
            (Cbor::Text("attStmt".into()), Cbor::Map(vec![])),
            (
                Cbor::Text("authData".into()),
                Cbor::Bytes(build_auth_data(
                    &p.rp_id(),
                    FLAG_UP | FLAG_AT,
                    0,
                    Some(&acd),
                )),
            ),
        ]);
        let cdj = client_data_json("webauthn.create", challenge, &p.origin());
        let mut body = serde_json::json!({
            "token": token,
            "response": {
                "clientDataJSON": crate::webauthn::b64e(&cdj),
                "attestationObject": crate::webauthn::b64e(&cbor_to_vec(&att)),
            },
        });
        if let Some(n) = name {
            body["name"] = serde_json::json!(n);
        }
        let verify_req: RegVerifyReq = serde_json::from_value(body).unwrap();
        register_passkey_verify(State(p.clone()), CookieJar::default(), Json(verify_req))
            .await
            .status()
    }

    #[tokio::test]
    async fn allowed_client_gets_link_that_registers_and_returns_to_rp() {
        let p = provider(&["amate"]).await;
        let return_to = format!("{RP_ORIGIN}/auth/login");
        let resp = invite(&p, basic("amate", "s3cret"), "New@Example.com ", &return_to).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
        let url = body_json(resp).await["url"].as_str().unwrap().to_string();
        assert!(url.starts_with("https://idp.example/invite?t="), "{url}");
        let token = token_of(&url);

        let page = invite_page(
            State(p.clone()),
            HeaderMap::new(),
            CookieJar::default(),
            Query(MagicQuery { t: token.clone() }),
        )
        .await;
        assert_eq!(page.status(), StatusCode::OK);
        let html = body_text(page).await;
        assert!(
            html.contains(&format!("AFTER=\"{return_to}\"")),
            "戻り先が焼き込まれる"
        );

        assert_eq!(register_with_token(&p, &token).await, StatusCode::CREATED);
        let fs = p.docs.as_deref().unwrap();
        assert!(
            crate::registration::has_passkey(fs, "new@example.com")
                .await
                .unwrap()
        );
        let cred = crate::registration::get_account(fs, "new@example.com")
            .await
            .unwrap()
            .unwrap();
        let claims = p.store.find_account(&cred.account_id).await.claims;
        assert_eq!(
            claims.get("email"),
            Some(&serde_json::json!("new@example.com"))
        );
        assert_eq!(
            claims.get("email_verified"),
            Some(&serde_json::json!(true)),
            "招待のリンクがメールの持ち主の確認を兼ねるので、RP には確認済みとして渡る"
        );
        assert_eq!(
            claims.get("name"),
            Some(&serde_json::json!("招待 太郎")),
            "登録で入れた氏名が RP に渡る"
        );

        let again = invite_page(
            State(p.clone()),
            HeaderMap::new(),
            CookieJar::default(),
            Query(MagicQuery { t: token }),
        )
        .await;
        assert_eq!(
            again.status(),
            StatusCode::BAD_REQUEST,
            "使った招待は二度使えない"
        );
    }

    #[tokio::test]
    async fn leftover_invite_cannot_replace_a_registered_passkey() {
        let p = provider(&["amate"]).await;
        let rt = format!("{RP_ORIGIN}/auth/login");
        let first = invite(&p, basic("amate", "s3cret"), "a@example.com", &rt).await;
        let first = token_of(body_json(first).await["url"].as_str().unwrap());
        let second = invite(&p, basic("amate", "s3cret"), "a@example.com", &rt).await;
        let second = token_of(body_json(second).await["url"].as_str().unwrap());
        let fs = p.docs.as_deref().unwrap();
        let second_opts = body_json(
            register_passkey_options(
                State(p.clone()),
                Json(serde_json::from_value(serde_json::json!({ "token": second })).unwrap()),
            )
            .await,
        )
        .await;
        assert_eq!(register_with_token(&p, &first).await, StatusCode::CREATED);
        let before = crate::registration::sole_credential(fs, "a@example.com")
            .await
            .unwrap();

        let opts = register_passkey_options(
            State(p.clone()),
            Json(serde_json::from_value(serde_json::json!({ "token": second })).unwrap()),
        )
        .await;
        assert_eq!(
            opts.status(),
            StatusCode::CONFLICT,
            "登録の後は、残りの招待で options を出さない"
        );

        let verify_req: RegVerifyReq = serde_json::from_value(serde_json::json!({
            "token": second,
            "response": { "clientDataJSON": "", "attestationObject": "" },
        }))
        .unwrap();
        let verify =
            register_passkey_verify(State(p.clone()), CookieJar::default(), Json(verify_req)).await;
        assert_eq!(
            verify.status(),
            StatusCode::CONFLICT,
            "登録の前に取った options があっても、verify で断る"
        );
        assert!(second_opts["challenge"].is_string());

        let after = crate::registration::sole_credential(fs, "a@example.com")
            .await
            .unwrap();
        assert_eq!(after.pub_x, before.pub_x);
        assert_eq!(after.credential_id, before.credential_id);
    }

    #[tokio::test]
    async fn registered_address_gets_no_link() {
        let p = provider(&["amate"]).await;
        let first = invite(
            &p,
            basic("amate", "s3cret"),
            "a@example.com",
            &format!("{RP_ORIGIN}/"),
        )
        .await;
        let token = token_of(body_json(first).await["url"].as_str().unwrap());
        assert_eq!(register_with_token(&p, &token).await, StatusCode::CREATED);

        let resp = invite(
            &p,
            basic("amate", "s3cret"),
            "a@example.com",
            &format!("{RP_ORIGIN}/"),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        assert_eq!(body["status"], "registered");
        assert!(body.get("url").is_none());
    }

    #[tokio::test]
    async fn clients_outside_the_allow_list_are_refused() {
        let p = provider(&["amate", "public"]).await;
        let rt = format!("{RP_ORIGIN}/auth/login");
        assert_eq!(
            invite(&p, basic("other", "s3cret"), "a@example.com", &rt)
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            invite(&p, basic("amate", "wrong"), "a@example.com", &rt)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let public = invite_create(
            State(p.clone()),
            HeaderMap::new(),
            form(&[
                ("client_id", "public"),
                ("email", "a@example.com"),
                ("return_to", &rt),
            ]),
        )
        .await;
        assert_eq!(
            public.status(),
            StatusCode::FORBIDDEN,
            "public client は許可一覧にあっても招待できない"
        );
        let nobody = provider(&[]).await;
        assert_eq!(
            invite(&nobody, basic("amate", "s3cret"), "a@example.com", &rt)
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
    }

    async fn disable(p: &Arc<Provider>, headers: HeaderMap, email: &str) -> Response {
        account_disable(State(p.clone()), headers, form(&[("email", email)])).await
    }

    #[tokio::test]
    async fn allowed_client_freezes_the_account_and_a_frozen_address_gets_no_link() {
        let p = provider(&["amate"]).await;
        let rt = format!("{RP_ORIGIN}/auth/login");
        let first = invite(&p, basic("amate", "s3cret"), "a@example.com", &rt).await;
        let token = token_of(body_json(first).await["url"].as_str().unwrap());
        assert_eq!(register_with_token(&p, &token).await, StatusCode::CREATED);

        let resp = disable(&p, basic("amate", "s3cret"), " A@Example.com").await;
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(body_json(resp).await["status"], "disabled");
        let fs = p.docs.as_deref().unwrap();
        assert!(
            crate::registration::get_account(fs, "a@example.com")
                .await
                .unwrap()
                .unwrap()
                .disabled
        );
        let audit = fs
            .query_eq("auditLog", "action", "disable_account")
            .await
            .unwrap();
        assert_eq!(audit.len(), 1);
        assert_eq!(
            crate::firestore::field_str(&audit[0].1, "actor"),
            Some("client:amate")
        );

        let again = disable(&p, basic("amate", "s3cret"), "a@example.com").await;
        assert_eq!(body_json(again).await["status"], "already_disabled");

        let reinvite = invite(&p, basic("amate", "s3cret"), "a@example.com", &rt).await;
        assert_eq!(reinvite.status(), StatusCode::OK);
        let body = body_json(reinvite).await;
        assert_eq!(
            body["status"], "disabled",
            "凍結中のアドレスには、登録済みと区別して返す"
        );
        assert!(body.get("url").is_none());
    }

    #[tokio::test]
    async fn an_idp_admin_is_never_frozen_through_the_rp_door() {
        let p = provider(&["amate"]).await;
        let rt = format!("{RP_ORIGIN}/auth/login");
        let first = invite(&p, basic("amate", "s3cret"), "boss@example.com", &rt).await;
        let token = token_of(body_json(first).await["url"].as_str().unwrap());
        assert_eq!(register_with_token(&p, &token).await, StatusCode::CREATED);
        let fs = p.docs.as_deref().unwrap();
        let account_id = crate::registration::get_account(fs, "boss@example.com")
            .await
            .unwrap()
            .unwrap()
            .account_id;
        crate::admin_store::grant_admin(fs, &account_id, "cli")
            .await
            .unwrap();

        let resp = disable(&p, basic("amate", "s3cret"), "boss@example.com").await;
        assert_eq!(resp.status(), StatusCode::CONFLICT);
        assert_eq!(body_json(resp).await["status"], "protected");
        assert!(
            !crate::registration::get_account(fs, "boss@example.com")
                .await
                .unwrap()
                .unwrap()
                .disabled
        );
        assert!(
            fs.query_eq("auditLog", "action", "disable_account")
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn freezing_an_unknown_address_reports_not_found() {
        let p = provider(&["amate"]).await;
        let resp = disable(&p, basic("amate", "s3cret"), "nobody@example.com").await;
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(body_json(resp).await["status"], "not_found");
    }

    #[tokio::test]
    async fn only_invite_clients_may_freeze() {
        let p = provider(&["amate", "public"]).await;
        let rt = format!("{RP_ORIGIN}/auth/login");
        let first = invite(&p, basic("amate", "s3cret"), "a@example.com", &rt).await;
        let token = token_of(body_json(first).await["url"].as_str().unwrap());
        assert_eq!(register_with_token(&p, &token).await, StatusCode::CREATED);

        assert_eq!(
            disable(&p, basic("other", "s3cret"), "a@example.com")
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            disable(&p, basic("amate", "wrong"), "a@example.com")
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let public = account_disable(
            State(p.clone()),
            HeaderMap::new(),
            form(&[("client_id", "public"), ("email", "a@example.com")]),
        )
        .await;
        assert_eq!(public.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            disable(&p, basic("amate", "s3cret"), "not-an-email")
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        let fs = p.docs.as_deref().unwrap();
        assert!(
            !crate::registration::get_account(fs, "a@example.com")
                .await
                .unwrap()
                .unwrap()
                .disabled
        );
    }

    #[tokio::test]
    async fn return_to_must_stay_under_a_registered_origin() {
        let p = provider(&["amate"]).await;
        for bad in [
            "https://evil.example/auth/login",
            "https://amate.example.evil.example/",
            "https://amate.example@evil.example/",
            "http://amate.example/auth/login",
            "javascript:alert(1)",
            "https://amate.example/\"</script>",
            "",
        ] {
            let resp = invite(&p, basic("amate", "s3cret"), "a@example.com", bad).await;
            assert_eq!(resp.status(), StatusCode::BAD_REQUEST, "{bad}");
        }
    }

    #[tokio::test]
    async fn ordinary_signup_token_is_not_an_invite() {
        let p = provider(&["amate"]).await;
        let fs = p.docs.as_deref().unwrap();
        let token = crate::registration::create_email_challenge(fs, "a@example.com")
            .await
            .unwrap();
        let resp = invite_page(
            State(p.clone()),
            HeaderMap::new(),
            CookieJar::default(),
            Query(MagicQuery { t: token }),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    async fn claims_of(p: &Arc<Provider>, email: &str) -> HashMap<String, serde_json::Value> {
        let fs = p.docs.as_deref().unwrap();
        let cred = crate::registration::get_account(fs, email)
            .await
            .unwrap()
            .unwrap();
        p.store.find_account(&cred.account_id).await.claims
    }

    #[tokio::test]
    async fn an_invite_needs_a_name_and_a_refused_try_keeps_the_invite_usable() {
        let p = provider(&["amate"]).await;
        let resp = invite(
            &p,
            basic("amate", "s3cret"),
            "n@example.com",
            &format!("{RP_ORIGIN}/auth/login"),
        )
        .await;
        let token = token_of(body_json(resp).await["url"].as_str().unwrap());
        assert_eq!(
            register_named(&p, &token, None).await,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            register_named(&p, &token, Some("   ")).await,
            StatusCode::BAD_REQUEST,
            "空白だけは氏名にならない"
        );
        assert_eq!(
            register_named(&p, &token, Some("  山田 花子 ")).await,
            StatusCode::CREATED,
            "断られた試しで招待は消えない"
        );
        assert_eq!(
            claims_of(&p, "n@example.com").await.get("name"),
            Some(&serde_json::json!("山田 花子"))
        );
    }

    #[tokio::test]
    async fn ordinary_signup_takes_the_name_optionally() {
        let p = provider(&[]).await;
        let fs = p.docs.as_deref().unwrap();
        let without = crate::registration::create_email_challenge(fs, "plain@example.com")
            .await
            .unwrap();
        assert_eq!(
            register_named(&p, &without, None).await,
            StatusCode::CREATED,
            "氏名を送らない登録（アプリからの登録など）は今までどおり"
        );
        assert!(
            !claims_of(&p, "plain@example.com")
                .await
                .contains_key("name")
        );
        let with = crate::registration::create_email_challenge(fs, "named@example.com")
            .await
            .unwrap();
        assert_eq!(
            register_named(&p, &with, Some("佐藤")).await,
            StatusCode::CREATED
        );
        assert_eq!(
            claims_of(&p, "named@example.com").await.get("name"),
            Some(&serde_json::json!("佐藤"))
        );
    }

    #[tokio::test]
    async fn a_name_that_is_too_long_or_has_control_characters_is_refused() {
        let p = provider(&[]).await;
        let fs = p.docs.as_deref().unwrap();
        for bad in [
            "あ".repeat(81),
            "a\nb".to_string(),
            "a\u{7}b".to_string(),
            "\u{202E}moc.elpmaxe".to_string(),
            "a\u{2066}b".to_string(),
            "a\u{200F}b".to_string(),
        ] {
            let token = crate::registration::create_email_challenge(fs, "bad@example.com")
                .await
                .unwrap();
            assert_eq!(
                register_named(&p, &token, Some(&bad)).await,
                StatusCode::BAD_REQUEST,
                "{bad:?}"
            );
        }
        let token = crate::registration::create_email_challenge(fs, "bad@example.com")
            .await
            .unwrap();
        assert_eq!(
            register_named(&p, &token, Some(&"あ".repeat(80))).await,
            StatusCode::CREATED
        );
    }

    #[tokio::test]
    async fn the_registration_page_asks_for_the_name() {
        let p = provider(&["amate"]).await;
        let resp = invite(
            &p,
            basic("amate", "s3cret"),
            "page@example.com",
            &format!("{RP_ORIGIN}/auth/login"),
        )
        .await;
        let token = token_of(body_json(resp).await["url"].as_str().unwrap());
        let html = body_text(
            invite_page(
                State(p.clone()),
                HeaderMap::new(),
                CookieJar::default(),
                Query(MagicQuery { t: token }),
            )
            .await,
        )
        .await;
        assert!(html.contains(r#"<input id="nm" autocomplete="name" maxlength="80">"#));
        assert!(html.contains("NAME_REQUIRED=!!AFTER"));
        let plain = passkey_register_page(&p, Lang::En, "tok", None, false, None, None).0;
        assert!(
            plain.contains(r#"AFTER="""#),
            "通常の登録では AFTER が空なので、氏名は任意"
        );
    }

    /// ログイン画面から始めた登録のリンク（/signup/verify）は、スマホでもアプリへ誘わず Web で済ませる。
    /// アプリへ移ると元のログインに戻れないため。/r ではアプリを勧めるが、Web で続けるボタンも初めから出す。
    #[tokio::test]
    async fn a_sign_up_started_from_the_sign_in_screen_stays_on_the_web() {
        let p = Arc::new(Provider::new("https://idp.example/oidc".to_string()));
        let from_sign_in = body_text(
            verify_form(
                State(p.clone()),
                HeaderMap::new(),
                CookieJar::default(),
                Query(VerifyQuery {
                    token: "tok".into(),
                }),
            )
            .await,
        )
        .await;
        assert!(from_sign_in.contains("WEB_ONLY=true"), "{from_sign_in}");
        let no_app = body_text(
            magic_redirect(
                State(p.clone()),
                HeaderMap::new(),
                CookieJar::default(),
                Query(MagicQuery { t: "tok".into() }),
            )
            .await,
        )
        .await;
        assert!(
            no_app.contains("WEB_ONLY=true"),
            "アプリを設定していなければ /r でも Web で済ませる"
        );
        let p = Arc::new(
            Provider::new("https://idp.example/oidc".to_string()).with_mobile_app(
                crate::MobileApp {
                    name: "Demo<App>".into(),
                    scheme: "com.example.demo".into(),
                    android_package: "com.example.pkg".into(),
                    apple_app_id: "TEAM123456.com.example.demo".into(),
                },
            ),
        );
        let app_link = body_text(
            magic_redirect(
                State(p.clone()),
                HeaderMap::new(),
                CookieJar::default(),
                Query(MagicQuery { t: "tok".into() }),
            )
            .await,
        )
        .await;
        assert!(app_link.contains("WEB_ONLY=false"));
        assert!(
            app_link.contains(r#"<div id="fallback">"#),
            "Web で続けるボタンが隠れている"
        );
        assert!(app_link.contains("Demo&lt;App&gt;"), "{app_link}");
        assert!(app_link.contains(r#"APP_SCHEME="com.example.demo",APP_PACKAGE="com.example.pkg",MAGIC="https://idp.example/r";"#), "{app_link}");
    }

    /// iPhone のときだけ、保存先は iCloud がよいと案内する（AMATE の要件の一覧の #3）。
    #[test]
    fn the_registration_page_recommends_icloud_on_iphone() {
        let p = Provider::new("https://idp.example/oidc".to_string());
        let html = passkey_register_page(&p, Lang::Ja, "tok", None, false, None, None).0;
        assert!(html.contains(r#"<p class="small" id="ioshint" hidden>iPhone では、パスキーの保存先を聞かれたら「パスワード」（iCloud）を選んでください。"#), "{html}");
        assert!(html.contains("document.getElementById('ioshint').hidden=!isIOS;"));
    }

    #[test]
    fn script_embedding_cannot_close_the_script_tag() {
        assert_eq!(
            js_string_literal("a</script>\""),
            "\"a\\u003c/script>\\\"\""
        );
        assert_eq!(js_string_literal(""), "\"\"");
    }
}
