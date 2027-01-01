use super::*;
use crate::audit_log::Outcome;

/// 管理画面の handler 用。未ログインはサインイン画面へ送り、それ以外は check_admin のとおり。
/// サインインの後の戻り先は管理画面のトップに固定する（開いていた URL を持ち回らないので、
/// 戻り先を外から差し込まれる余地が無い）。
pub(super) async fn require_admin(
    p: &Provider,
    jar: &CookieJar,
    lang: Lang,
) -> Result<String, Response> {
    check_admin(p, jar, lang).await.map_err(|denied| {
        denied.unwrap_or_else(|| {
            Redirect::to(&format!("{}?next=admin", sign_in_page(p))).into_response()
        })
    })
}

/// ログイン済セッションが管理者か確認する。未ログインは Err(None)、非管理者は 403、
/// Firestore 未接続（ローカル既定構成）は 503 で fail-closed にする。
/// Firestore を先に見る: 未接続の構成では demo-rp も解決できず、サインインへ送っても行き止まりになる。
async fn check_admin(
    p: &Provider,
    jar: &CookieJar,
    lang: Lang,
) -> Result<String, Option<Response>> {
    let fs = p.docs.as_deref().ok_or_else(|| {
        Some(text(
            StatusCode::SERVICE_UNAVAILABLE,
            lang,
            "[[The admin console is not available.]]",
        ))
    })?;
    let account_id = match session_account(p, jar).await {
        Ok(a) => a.ok_or(None)?,
        Err(e) => {
            return Err(Some(server_error(
                lang,
                "require_admin: get_session",
                &e.to_string(),
            )));
        }
    };
    match crate::admin_store::is_admin(fs, &account_id).await {
        Ok(true) => Ok(account_id),
        Ok(false) => Err(Some(text(
            StatusCode::FORBIDDEN,
            lang,
            "[[Only admins can open this page.]]",
        ))),
        Err(e) => {
            tracing::error!("require_admin: is_admin check failed for {account_id}: {e}");
            Err(Some(text(
                StatusCode::SERVICE_UNAVAILABLE,
                lang,
                "[[The admin console is not available.]]",
            )))
        }
    }
}

/// サインイン画面（demo_start）の道。base_path があるときの `/oidc/` は `/oidc` へ転送され、
/// その転送はクエリを落とすので、末尾のスラッシュを付けない。
pub(super) fn sign_in_page(p: &Provider) -> String {
    if p.base_path.is_empty() {
        "/".to_string()
    } else {
        p.base_path.clone()
    }
}

/// require_admin を通した上で &Firestore も返す（ほぼ全ハンドラが両方必要とする共通パターン）。
/// require_admin が Ok を返した時点で p.docs は必ず Some（内部で確認済み）。
async fn require_admin_fs<'p>(
    p: &'p Provider,
    jar: &CookieJar,
    lang: Lang,
) -> Result<(String, &'p dyn crate::document_store::DocumentStore), Response> {
    let account_id = require_admin(p, jar, lang).await?;
    let fs = p
        .docs
        .as_deref()
        .expect("require_admin already confirmed firestore is configured");
    Ok((account_id, fs))
}

/// 疎通確認用: 自分が管理者として認識されているかを返す。JSON の口なので、未ログインは
/// サインイン画面へ送らずに 401 を返す（転送を追う呼び手が 200 の HTML を成功と取り違える）。
pub(super) async fn whoami(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let lang = Lang::from_headers(&headers);
    match check_admin(&p, &jar, lang).await {
        Ok(account_id) => Json(serde_json::json!({ "account_id": account_id })).into_response(),
        Err(Some(r)) => r,
        Err(None) => text(StatusCode::UNAUTHORIZED, lang, "[[Please sign in.]]"),
    }
}

/* ===== 共有レンダリングヘルパー ===== */

/// HTML本文・属性値の両方で安全なエスケープ（&<>"'）。
/// mailer.rs::escape は &<> のみで引用符を含まないため属性値には不十分——ここでは別に持つ。
pub(super) fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn nav(p: &Provider) -> String {
    format!(
        r#"<nav><a href="{home}">[[Admin console]]</a><a href="{users}">[[Users]]</a><a href="{clients}">[[Clients]]</a><a href="{iats}">[[IATs]]</a><a href="{audit}">[[Audit log]]</a><form method="post" action="{logout}"><input type="hidden" name="confirm" value="1"><button type="submit">[[Sign out]]</button></form></nav>"#,
        home = p.path("/admin"),
        users = p.path("/admin/users"),
        clients = p.path("/admin/clients"),
        iats = p.path("/admin/iats"),
        audit = p.path("/admin/audit"),
        logout = p.path("/end-session"),
    )
}

/// register.rs::page と同じ骨格に管理者ナビを追加した共有レイアウト。
fn page(p: &Provider, lang: Lang, title: &str, body: &str) -> Html<String> {
    let html = format!(
        r#"<!doctype html><html lang="__LANG__"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>
:root{{--indigo:#3f51b5;--indigo-d:#303f9f;--bg:#fafafa;--border:#e0e0e0}}
body{{font-family:-apple-system,'Helvetica Neue',sans-serif;max-width:960px;margin:0 auto;padding:24px 16px;line-height:1.6;color:#1a1a1a}}
nav{{margin-bottom:24px;padding-bottom:12px;border-bottom:1px solid var(--border)}}
nav a{{margin-right:16px;color:var(--indigo);text-decoration:none;font-weight:500}}
nav a:hover,nav button:hover{{text-decoration:underline}}
nav form{{display:inline}}
nav button{{font:inherit;background:none;border:0;padding:0;color:var(--indigo);font-weight:500;cursor:pointer}}
h1{{font-size:1.4rem}}
table{{width:100%;border-collapse:collapse;margin:16px 0}}
th,td{{text-align:left;padding:8px 12px;border-bottom:1px solid var(--border);font-size:14px;vertical-align:top}}
th{{color:#666;font-weight:600}}
tr:hover{{background:var(--bg)}}
.badge{{display:inline-block;padding:2px 8px;border-radius:10px;font-size:12px;font-weight:600}}
.badge-warn{{background:#fce8e6;color:#c5221f}}
.badge-ok{{background:#e6f4ea;color:#137333}}
.btn{{display:inline-block;padding:8px 16px;font-size:14px;font-weight:500;background:var(--indigo);color:#fff;border:0;border-radius:6px;cursor:pointer;text-decoration:none}}
.btn:hover{{background:var(--indigo-d)}}
.btn-danger{{background:#c5221f}}
.btn-danger:hover{{background:#a3170f}}
form.inline{{display:inline-block;margin-right:8px}}
input,textarea{{display:block;width:100%;box-sizing:border-box;padding:8px;margin:6px 0 14px;font-size:14px;border:1px solid var(--border);border-radius:4px;font-family:inherit}}
label{{display:block;font-size:13px;color:#666;font-weight:600;margin-top:10px}}
code{{background:var(--bg);padding:2px 6px;border-radius:4px;font-size:13px}}
</style>
</head><body>{nav}{body}</body></html>"#,
        nav = nav(p),
    );
    Html(localize(&html, lang))
}

/// 人に見せる素の文言の応答（フォームの POST の結果としてブラウザにそのまま出る）。
fn text(status: StatusCode, lang: Lang, template: &str) -> Response {
    (status, localize(template, lang)).into_response()
}

fn redirect(p: &Provider, path: &str) -> Response {
    Redirect::to(&p.path(path)).into_response()
}

fn server_error(lang: Lang, context: &str, e: &str) -> Response {
    tracing::error!("{context}: {e}");
    text(
        StatusCode::INTERNAL_SERVER_ERROR,
        lang,
        "[[Something went wrong. Please try again.]]",
    )
}

/// 監査の記録を書けなかったので、何も変えずに断る。
fn audit_unavailable(lang: Lang, context: &str, e: &str) -> Response {
    tracing::error!("{context}: audit log unavailable, change refused: {e}");
    text(
        StatusCode::SERVICE_UNAVAILABLE,
        lang,
        "[[The change was not made because the audit log could not be written. Please try again later.]]",
    )
}

fn op_error(lang: Lang, context: &str, e: crate::account_admin::OpError) -> Response {
    match e {
        crate::account_admin::OpError::AuditUnavailable(e) => audit_unavailable(lang, context, &e),
        e => server_error(lang, context, &e.to_string()),
    }
}

/* ===== ホーム ===== */

pub(super) async fn admin_home(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    if let Err(r) = require_admin(&p, &jar, Lang::from_headers(&headers)).await {
        return r;
    }
    page(
        &p,
        Lang::from_headers(&headers),
        "[[Admin console]]",
        "<h1>[[Admin console]]</h1><p>[[Choose an action from the navigation above.]]</p>",
    )
    .into_response()
}

/* ===== ユーザー管理 ===== */

pub(super) async fn users_list(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let (_viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    // list_accounts と list_admins は互いに依存しないため並行に投げる。
    let (accounts_result, admins_result) = tokio::join!(
        crate::registration::list_accounts(fs),
        crate::admin_store::list_admins(fs)
    );
    let mut accounts = match accounts_result {
        Ok(a) => a,
        Err(e) => return server_error(Lang::from_headers(&headers), "users_list", &e),
    };
    accounts.sort_by(|a, b| a.email.cmp(&b.email));
    let admins: std::collections::HashSet<String> = match admins_result {
        Ok(v) => v.into_iter().collect(),
        Err(e) => {
            tracing::error!("users_list: list_admins: {e}");
            Default::default()
        }
    };

    let rows: String = accounts
        .iter()
        .map(|a| {
            let status = if a.disabled {
                r#"<span class="badge badge-warn">[[Disabled]]</span>"#
            } else {
                r#"<span class="badge badge-ok">[[Active]]</span>"#
            };
            let admin_badge = if admins.contains(&a.account_id) {
                r#" <span class="badge badge-ok">[[Admin]]</span>"#
            } else {
                ""
            };
            format!(
                r#"<tr><td><a href="{href}">{email}</a>{admin_badge}</td><td>{status}</td><td>{passkeys}</td><td>{created_at}</td></tr>"#,
                href = esc(&p.path(&format!("/admin/users/{}", a.account_id))),
                email = esc(&a.email),
                passkeys = a.passkeys,
                created_at = esc(&crate::firestore::rfc3339(a.created_at)),
            )
        })
        .collect();

    let body = format!(
        "<h1>{heading}</h1><table><tr><th>[[Email address]]</th><th>[[Status]]</th><th>[[Passkeys]]</th><th>[[Registered]]</th></tr>{rows}</table>",
        heading = localize("[[Users ({n})]]", Lang::from_headers(&headers))
            .replace("{n}", &accounts.len().to_string()),
    );
    page(&p, Lang::from_headers(&headers), "[[Users]]", &body).into_response()
}

pub(super) async fn user_detail(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    // find_email/is_admin/list_for_target はいずれも account_id だけで開始できるため並行に
    // 投げる。get_credential だけは email 解決後でないと呼べないので後続で直列にする。
    let (email_result, is_admin_result, audit) = tokio::join!(
        crate::registration::find_email_by_account_id(fs, &account_id),
        crate::admin_store::is_admin(fs, &account_id),
        async {
            crate::audit_log::list_for_target(fs, &account_id)
                .await
                .unwrap_or_default()
        },
    );
    let email = match email_result {
        Ok(Some(e)) => e,
        Ok(None) => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[User not found]]",
            );
        }
        Err(e) => return server_error(Lang::from_headers(&headers), "user_detail: find_email", &e),
    };
    let cred = match crate::registration::get_account(fs, &email).await {
        Ok(Some(a)) => a,
        Ok(None) => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[User not found]]",
            );
        }
        Err(e) => {
            return server_error(Lang::from_headers(&headers), "user_detail: get_account", &e);
        }
    };
    let passkeys = match crate::registration::list_credentials(fs, &cred).await {
        Ok(v) => v,
        Err(e) => {
            return server_error(
                Lang::from_headers(&headers),
                "user_detail: list_credentials",
                &e,
            );
        }
    };
    let passkey_table = if passkeys.is_empty() {
        "<p>[[No passkeys. The user can register again with the same account.]]</p>".to_string()
    } else {
        let rows: String = passkeys
            .iter()
            .map(|c| {
                format!(
                    "<tr><td><code>{id}</code></td><td>{kind}</td><td>{sign_count}</td><td>{created}</td><td>{last}</td></tr>",
                    id = esc(&c.credential_id),
                    kind = esc(crate::webauthn::authenticator_name(&c.aaguid).unwrap_or(&c.aaguid)),
                    sign_count = c.sign_count,
                    created = esc(&crate::firestore::rfc3339(c.created_at)),
                    last = c.last_used_at.map(|t| esc(&crate::firestore::rfc3339(t))).unwrap_or_default(),
                )
            })
            .collect();
        format!(
            "<table><tr><th>credential_id</th><th>[[Authenticator]]</th><th>[[Signature counter]]</th><th>[[Registered]]</th><th>[[Last used]]</th></tr>{rows}</table>"
        )
    };
    let is_admin_user = match is_admin_result {
        Ok(b) => b,
        Err(e) => return server_error(Lang::from_headers(&headers), "user_detail: is_admin", &e),
    };
    let is_self = account_id == viewer;
    // 自分の passkey は消させない（セッションも失効し、すぐ締め出される）。
    let passkey_table = if is_self || is_admin_user {
        passkey_table
    } else {
        format!(
            r#"{passkey_table}<form class="inline" method="post" action="{action}" onsubmit="return confirm('[[Remove all passkeys of this user? The account and profile are kept, and the user can register again as the same person. Sessions and tokens are also revoked.]]')"><button class="btn btn-danger" type="submit">[[Remove passkeys only]]</button></form>"#,
            action = esc(&p.path(&format!("/admin/users/{account_id}/delete-passkeys"))),
        )
    };

    let disable_control = if cred.disabled {
        let delete_control = if is_admin_user {
            r#"<span style="color:#666;font-size:13px">[[Admins cannot be deleted (revoke admin first).]]</span>"#.to_string()
        } else {
            format!(
                r#"<form class="inline" method="post" action="{action}" onsubmit="return confirm('[[Delete this account permanently? Its passkey, profile, and notification registration are also removed, and this cannot be undone (the CIBA approval history is kept).]]')"><button class="btn btn-danger" type="submit">[[Delete]]</button></form>"#,
                action = esc(&p.path(&format!("/admin/users/{account_id}/delete"))),
            )
        };
        format!(
            r#"<form class="inline" method="post" action="{action}"><button class="btn" type="submit">[[Enable]]</button></form> {delete_control}"#,
            action = esc(&p.path(&format!("/admin/users/{account_id}/enable"))),
        )
    } else if is_self {
        r#"<span style="color:#666;font-size:13px">[[You cannot disable yourself (your session would end immediately).]]</span>"#.to_string()
    } else {
        format!(
            r#"<form class="inline" method="post" action="{action}" onsubmit="return confirm('[[Disable this account? Its sessions and tokens are also revoked.]]')"><button class="btn btn-danger" type="submit">[[Disable]]</button></form>"#,
            action = esc(&p.path(&format!("/admin/users/{account_id}/disable"))),
        )
    };

    let sign_out_control = format!(
        r#"<form class="inline" method="post" action="{action}" onsubmit="return confirm('[[Sign this user out of all devices? Their sessions and tokens are revoked. The account is not disabled, and the user can sign in again with a passkey.]]')"><button class="btn" type="submit">[[Sign out of all devices]]</button></form>"#,
        action = esc(&p.path(&format!("/admin/users/{account_id}/sign-out-everywhere"))),
    );

    let admin_control = if is_admin_user {
        let msg = if is_self {
            "[[Revoke your own admin rights?]]"
        } else {
            "[[Revoke admin rights?]]"
        };
        format!(
            r#"<form class="inline" method="post" action="{action}" onsubmit="return confirm('{msg}')"><button class="btn btn-danger" type="submit">[[Revoke admin]]</button></form>"#,
            action = esc(&p.path(&format!("/admin/users/{account_id}/revoke-admin"))),
        )
    } else {
        format!(
            r#"<form class="inline" method="post" action="{action}"><button class="btn" type="submit">[[Make admin]]</button></form>"#,
            action = esc(&p.path(&format!("/admin/users/{account_id}/grant-admin"))),
        )
    };

    let audit_rows: String = audit
        .iter()
        .map(|e| {
            format!(
                "<tr><td>{at}</td><td>{actor}</td><td>{action}</td><td>{detail}</td></tr>",
                at = esc(&crate::firestore::rfc3339(e.at)),
                actor = esc(&e.actor),
                action = esc(&e.action),
                detail = esc(&e.details_shown()),
            )
        })
        .collect();
    let audit_table = if audit.is_empty() {
        "<p>[[No history.]]</p>".to_string()
    } else {
        format!(
            "<table><tr><th>[[Time]]</th><th>[[Actor]]</th><th>[[Action]]</th><th>[[Details]]</th></tr>{audit_rows}</table>"
        )
    };

    let body = format!(
        r#"<h1>{email}</h1>
<p>account_id: <code>{account_id}</code></p>
<p>[[Status]]: {status} / [[Role]]: {admin_status}</p>
<p>{disable_control} {sign_out_control} {admin_control}</p>
<h2>[[Passkeys]]</h2>
{passkey_table}
<h2>[[History]]</h2>
{audit_table}
<p><a href="{back}">&larr; [[Back to the list]]</a></p>"#,
        email = esc(&email),
        account_id = esc(&account_id),
        status = if cred.disabled {
            "[[Disabled]]"
        } else {
            "[[Active]]"
        },
        admin_status = if is_admin_user {
            "[[Admin]]"
        } else {
            "[[Regular user]]"
        },
        back = esc(&p.path("/admin/users")),
    );
    page(
        &p,
        Lang::from_headers(&headers),
        &format!("[[User]]: {}", esc(&email)),
        &body,
    )
    .into_response()
}

pub(super) async fn user_disable(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    // 表示上はボタンを隠すだけなので、直接POSTされた場合に備えここでも再チェックする。
    if account_id == viewer {
        return text(
            StatusCode::FORBIDDEN,
            Lang::from_headers(&headers),
            "[[You cannot disable yourself]]",
        );
    }
    let email = match crate::registration::find_email_by_account_id(fs, &account_id).await {
        Ok(Some(e)) => e,
        Ok(None) => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[User not found]]",
            );
        }
        Err(e) => {
            return server_error(Lang::from_headers(&headers), "user_disable: find_email", &e);
        }
    };
    if let Err(e) = crate::account_admin::disable_account(fs, &*p.store, &viewer, &email).await {
        return op_error(Lang::from_headers(&headers), "user_disable", e);
    }
    redirect(&p, &format!("/admin/users/{account_id}"))
}

/// 全部の端末からログアウトさせる（凍結とは別。アカウントはそのままで、passkey でログインし直せる）。
/// 自分に使えば、この画面の session も消え、戻り先でログインし直しになる。
pub(super) async fn user_sign_out_everywhere(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let email = match crate::registration::find_email_by_account_id(fs, &account_id).await {
        Ok(Some(e)) => e,
        Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[User not found]]"),
        Err(e) => return server_error(lang, "user_sign_out_everywhere: find_email", &e),
    };
    match crate::account_admin::sign_out_everywhere(fs, &*p.store, &viewer, &email, "").await {
        Ok(Some(_)) => redirect(&p, &format!("/admin/users/{account_id}")),
        Ok(None) => text(StatusCode::NOT_FOUND, lang, "[[User not found]]"),
        Err(e) => op_error(lang, "user_sign_out_everywhere", e),
    }
}

pub(super) async fn user_enable(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let email = match crate::registration::find_email_by_account_id(fs, &account_id).await {
        Ok(Some(e)) => e,
        Ok(None) => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[User not found]]",
            );
        }
        Err(e) => return server_error(Lang::from_headers(&headers), "user_enable: find_email", &e),
    };
    if let Err(e) = crate::account_admin::enable_account(fs, &viewer, &email).await {
        return op_error(Lang::from_headers(&headers), "user_enable", e);
    }
    redirect(&p, &format!("/admin/users/{account_id}"))
}

/// passkey だけを全部消す（アカウントと sub は残る）。
pub(super) async fn user_delete_passkeys(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if account_id == viewer {
        return text(
            StatusCode::CONFLICT,
            lang,
            "[[You cannot remove your own passkeys here.]]",
        );
    }
    // 管理者の passkey は消さない（0 本のアカウントには招待で登録し直せるので、管理者の権限ごと引き継がれうる）。
    match crate::admin_store::is_admin(fs, &account_id).await {
        Ok(true) => {
            return text(
                StatusCode::CONFLICT,
                lang,
                "[[The passkeys of an admin cannot be removed. Revoke admin first.]]",
            );
        }
        Ok(false) => {}
        Err(e) => return server_error(lang, "user_delete_passkeys: is_admin", &e),
    }
    let email = match crate::registration::find_email_by_account_id(fs, &account_id).await {
        Ok(Some(e)) => e,
        Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[User not found]]"),
        Err(e) => return server_error(lang, "user_delete_passkeys: find_email", &e),
    };
    match crate::account_admin::delete_passkeys(fs, &*p.store, &viewer, &email).await {
        Ok(Some(_)) => redirect(&p, &format!("/admin/users/{account_id}")),
        Ok(None) => text(StatusCode::NOT_FOUND, lang, "[[User not found]]"),
        Err(e) => op_error(lang, "user_delete_passkeys", e),
    }
}

pub(super) async fn user_delete(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    // 表示上はボタンを隠すだけなので、直接POSTされた場合に備えここでも再チェックする。
    match crate::admin_store::is_admin(fs, &account_id).await {
        Ok(true) => {
            return text(
                StatusCode::CONFLICT,
                Lang::from_headers(&headers),
                "[[Admins cannot be deleted. Revoke admin first]]",
            );
        }
        Ok(false) => {}
        Err(e) => return server_error(Lang::from_headers(&headers), "user_delete: is_admin", &e),
    }
    let email = match crate::registration::find_email_by_account_id(fs, &account_id).await {
        Ok(Some(e)) => e,
        Ok(None) => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[User not found]]",
            );
        }
        Err(e) => return server_error(Lang::from_headers(&headers), "user_delete: find_email", &e),
    };
    match crate::account_admin::delete_account(fs, &*p.store, &viewer, &email).await {
        Ok(crate::account_admin::DeleteOutcome::Deleted(_)) => redirect(&p, "/admin/users"),
        Ok(crate::account_admin::DeleteOutcome::NotDisabled) => text(
            StatusCode::CONFLICT,
            Lang::from_headers(&headers),
            "[[An account that is not disabled cannot be deleted. Disable it first]]",
        ),
        Ok(crate::account_admin::DeleteOutcome::NotFound) => text(
            StatusCode::NOT_FOUND,
            Lang::from_headers(&headers),
            "[[User not found]]",
        ),
        Err(e) => op_error(Lang::from_headers(&headers), "user_delete", e),
    }
}

pub(super) async fn user_grant_admin(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let rec = match crate::audit_log::begin(fs, &viewer, "grant_admin", &account_id, "").await {
        Ok(r) => r,
        Err(e) => return audit_unavailable(Lang::from_headers(&headers), "user_grant_admin", &e),
    };
    let r = crate::admin_store::grant_admin(fs, &account_id, &viewer).await;
    let (result, outcome) = match &r {
        Ok(crate::admin_store::GrantAdminResult::Granted) => (Outcome::Done, String::new()),
        Ok(crate::admin_store::GrantAdminResult::AlreadyAdmin) => {
            (Outcome::Unchanged, "already_admin".into())
        }
        Ok(crate::admin_store::GrantAdminResult::Conflict) => (Outcome::Refused, "conflict".into()),
        Err(e) => (Outcome::Failed, e.clone()),
    };
    crate::audit_log::finish(fs, rec, result, &outcome).await;
    match r {
        Ok(crate::admin_store::GrantAdminResult::Granted)
        | Ok(crate::admin_store::GrantAdminResult::AlreadyAdmin) => {
            redirect(&p, &format!("/admin/users/{account_id}"))
        }
        Ok(crate::admin_store::GrantAdminResult::Conflict) => text(
            StatusCode::CONFLICT,
            Lang::from_headers(&headers),
            "[[This conflicted with another change. Please try again]]",
        ),
        Err(e) => server_error(Lang::from_headers(&headers), "user_grant_admin", &e),
    }
}

pub(super) async fn user_revoke_admin(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(account_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let rec = match crate::audit_log::begin(fs, &viewer, "revoke_admin", &account_id, "").await {
        Ok(r) => r,
        Err(e) => return audit_unavailable(Lang::from_headers(&headers), "user_revoke_admin", &e),
    };
    let r = crate::admin_store::revoke_admin(fs, &account_id).await;
    let (result, outcome) = match &r {
        Ok(crate::admin_store::RevokeAdminResult::Revoked) => (Outcome::Done, String::new()),
        Ok(crate::admin_store::RevokeAdminResult::NotAdmin) => {
            (Outcome::Unchanged, "not_admin".into())
        }
        Ok(crate::admin_store::RevokeAdminResult::LastAdminGuard) => {
            (Outcome::Refused, "last_admin".into())
        }
        Ok(crate::admin_store::RevokeAdminResult::Conflict) => {
            (Outcome::Refused, "conflict".into())
        }
        Err(e) => (Outcome::Failed, e.clone()),
    };
    crate::audit_log::finish(fs, rec, result, &outcome).await;
    match r {
        Ok(crate::admin_store::RevokeAdminResult::Revoked) => {
            if account_id == viewer {
                // 自分自身を剥奪した直後は require_admin が以降のアクセスを全て弾くため、
                // 管理画面内へリダイレクトすると即403になる。管理画面外の完了表示で終える。
                return page(
                    &p,
                    Lang::from_headers(&headers),
                    "[[You gave up admin rights]]",
                    "<h1>[[You gave up admin rights]]</h1><p>[[You can no longer access the admin console.]]</p>",
                )
                .into_response();
            }
            redirect(&p, &format!("/admin/users/{account_id}"))
        }
        Ok(crate::admin_store::RevokeAdminResult::NotAdmin) => {
            redirect(&p, &format!("/admin/users/{account_id}"))
        }
        Ok(crate::admin_store::RevokeAdminResult::LastAdminGuard) => text(
            StatusCode::CONFLICT,
            Lang::from_headers(&headers),
            "[[The last admin cannot be revoked]]",
        ),
        Ok(crate::admin_store::RevokeAdminResult::Conflict) => text(
            StatusCode::CONFLICT,
            Lang::from_headers(&headers),
            "[[This conflicted with another change. Please try again]]",
        ),
        Err(e) => server_error(Lang::from_headers(&headers), "user_revoke_admin", &e),
    }
}

pub(super) async fn audit_list(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let (_viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let entries = match crate::audit_log::list_recent(fs, 200).await {
        Ok(e) => e,
        Err(e) => return server_error(Lang::from_headers(&headers), "audit_list", &e),
    };
    let rows: String = entries
        .iter()
        .map(|e| {
            format!(
                "<tr><td>{at}</td><td>{actor}</td><td>{action}</td><td>{target}</td><td>{detail}</td></tr>",
                at = esc(&crate::firestore::rfc3339(e.at)),
                actor = esc(&e.actor),
                action = esc(&e.action),
                target = esc(&e.target),
                detail = esc(&e.details_shown()),
            )
        })
        .collect();
    let lang = Lang::from_headers(&headers);
    let heading =
        localize("[[Audit log (latest {n})]]", lang).replace("{n}", &entries.len().to_string());
    let body = format!(
        "<h1>{heading}</h1><table><tr><th>[[Time]]</th><th>[[Actor]]</th><th>[[Action]]</th><th>[[Target]]</th><th>[[Details]]</th></tr>{rows}</table>",
    );
    page(&p, lang, "[[Audit log]]", &body).into_response()
}

/* ===== クライアント管理 ===== */

pub(super) async fn clients_list(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let (_viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let mut clients = match crate::dcr_store::list_clients(fs).await {
        Ok(c) => c,
        Err(e) => return server_error(Lang::from_headers(&headers), "clients_list", &e),
    };
    clients.sort_by(|a, b| a.client_id.cmp(&b.client_id));
    let rows: String = clients
        .iter()
        .map(|c| {
            format!(
                r#"<tr><td><a href="{href}">{id}</a></td><td>{auth}</td><td>{grants}</td></tr>"#,
                href = esc(&p.path(&format!("/admin/clients/{}", c.client_id))),
                id = esc(&c.client_id),
                auth = esc(&c.token_endpoint_auth_method),
                grants = esc(&c.grant_types.join(", ")),
            )
        })
        .collect();
    let body = format!(
        "<h1>{heading}</h1><table><tr><th>[[Client ID]]</th><th>[[Auth method]]</th><th>[[Grant types]]</th></tr>{rows}</table>",
        heading = localize("[[Clients ({n})]]", Lang::from_headers(&headers))
            .replace("{n}", &clients.len().to_string()),
    );
    page(&p, Lang::from_headers(&headers), "[[Clients]]", &body).into_response()
}

pub(super) async fn client_detail(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
) -> Response {
    let (_viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let c = match crate::dcr_store::load_client(fs, &client_id).await {
        Some(c) => c,
        None => {
            return text(
                StatusCode::NOT_FOUND,
                Lang::from_headers(&headers),
                "[[Client not found]]",
            );
        }
    };

    let redirect_uris: String = if c.redirect_uris.is_empty() {
        "<li>[[(none)]]</li>".to_string()
    } else {
        c.redirect_uris
            .iter()
            .map(|u| format!("<li><code>{}</code></li>", esc(u)))
            .collect()
    };
    let jwks: String = if c.jwks.is_empty() {
        "<li>[[(none)]]</li>".to_string()
    } else {
        c.jwks
            .iter()
            .map(|k| format!("<li>kid=<code>{}</code></li>", esc(&k.kid)))
            .collect()
    };
    // 空なら「サインアウトの戻り先が無い＝end_session が not registered で落ちる」状態。
    // 画面に出ていないと今回のように原因が見えないので、空であることも明示する。
    let post_logout_redirect_uris: String = if c.post_logout_redirect_uris.is_empty() {
        "<li>[[(none — this client has no return address after sign-out)]]</li>".to_string()
    } else {
        c.post_logout_redirect_uris
            .iter()
            .map(|u| format!("<li><code>{}</code></li>", esc(u)))
            .collect()
    };

    let body = format!(
        r#"<h1>{id}</h1>
<p>token_endpoint_auth_method: <code>{auth}</code></p>
<p>client_secret: {secret}</p>
{clear_secret}<p>grant_types: {grants}</p>
<p>redirect_uris:</p><ul>{redirect_uris}</ul>
<p>post_logout_redirect_uris:</p><ul>{post_logout_redirect_uris}</ul>
<form method="post" action="{post_logout_action}">
<label for="post_logout_redirect_uris">[[post_logout_redirect_uris (one per line; leave empty for no return address)]]</label>
<textarea id="post_logout_redirect_uris" name="post_logout_redirect_uris" rows="3" cols="60">{post_logout_value}</textarea>
<button class="btn" type="submit">[[Save return addresses]]</button>
</form>
<p>initiate_login_uri: {initiate_login}</p>
<form method="post" action="{initiate_login_action}">
<label for="initiate_login_uri">[[initiate_login_uri (where an expired sign-in is sent to start again; leave empty to show the expired message)]]</label>
<input id="initiate_login_uri" name="initiate_login_uri" size="60" value="{initiate_login_value}">
<button class="btn" type="submit">[[Save sign-in start address]]</button>
</form>
<p>jwks_uri: {jwks_uri}</p>
<p>jwks kids:</p><ul>{jwks}</ul>
<p>require_par: {par} / require_pkce: {pkce} / dpop_bound: {dpop}</p>
<form method="post" action="{par_action}"><input type="hidden" name="require_par" value="{par_next}"><button class="btn" type="submit">{par_label}</button></form>
<form method="post" action="{dpop_action}"{dpop_confirm}><input type="hidden" name="dpop_bound" value="{dpop_next}"><button class="btn" type="submit">{dpop_label}</button></form>
<form method="post" action="{revoke_action}" onsubmit="return confirm('[[Revoke this client? This cannot be undone.]]')"><button class="btn btn-danger" type="submit">[[Revoke]]</button></form>
<p><a href="{back}">&larr; [[Back to the list]]</a></p>"#,
        id = esc(&c.client_id),
        auth = esc(&c.token_endpoint_auth_method),
        secret = if c.client_secret.is_some() {
            "[[Set]]"
        } else {
            "[[None]]"
        },
        // 秘密で入らない client の秘密は使われないので、消せるようにする（basic の client では出さない）。
        clear_secret = if !signs_in_with_secret(&c) && c.client_secret.is_some() {
            format!(
                r#"<form method="post" action="{}" onsubmit="return confirm('[[Remove the secret of this client? It cannot be restored.]]')"><button class="btn btn-danger" type="submit">[[Remove secret]]</button></form>
"#,
                esc(&p.path(&format!("/admin/clients/{}/clear-secret", c.client_id)))
            )
        } else {
            String::new()
        },
        grants = esc(&c.grant_types.join(", ")),
        post_logout_value = esc(&c.post_logout_redirect_uris.join("\n")),
        post_logout_action = esc(&p.path(&format!("/admin/clients/{}/post-logout", c.client_id))),
        initiate_login = c
            .initiate_login_uri
            .as_deref()
            .map(|u| format!("<code>{}</code>", esc(u)))
            .unwrap_or_else(|| "[[None]]".into()),
        initiate_login_value = esc(c.initiate_login_uri.as_deref().unwrap_or("")),
        initiate_login_action =
            esc(&p.path(&format!("/admin/clients/{}/initiate-login", c.client_id))),
        jwks_uri = c
            .jwks_uri
            .as_deref()
            .map(esc)
            .unwrap_or_else(|| "[[None]]".into()),
        par = c.require_par,
        pkce = c.require_pkce,
        dpop = c.dpop_bound,
        par_action = esc(&p.path(&format!("/admin/clients/{}/require-par", c.client_id))),
        par_next = !c.require_par,
        par_label = if c.require_par {
            "[[Stop requiring PAR]]"
        } else {
            "[[Require PAR]]"
        },
        dpop_action = esc(&p.path(&format!("/admin/clients/{}/dpop-bound", c.client_id))),
        dpop_next = !c.dpop_bound,
        // DPoP の proof を送らない client は、必須にすると token を受け取れなくなる（oidc.rs の token 口）。
        dpop_confirm = if c.dpop_bound {
            ""
        } else {
            r#" onsubmit="return confirm('[[Require DPoP for this client? A client that does not send DPoP proofs can no longer sign in.]]')""#
        },
        dpop_label = if c.dpop_bound {
            "[[Stop requiring DPoP]]"
        } else {
            "[[Require DPoP]]"
        },
        revoke_action = esc(&p.path(&format!("/admin/clients/{}/revoke", c.client_id))),
        back = esc(&p.path("/admin/clients")),
    );
    page(
        &p,
        Lang::from_headers(&headers),
        &format!("[[Client]]: {}", esc(&c.client_id)),
        &body,
    )
    .into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct PostLogoutForm {
    post_logout_redirect_uris: String,
}

/// 既存クライアントのサインアウトの戻り先を差し替える。
///
/// DCR で登録した client に後から戻り先を足すための口（登録は単回消費の IAT を焼くので
/// 作り直させると client_id が変わり RP 側も巻き込む）。
///
/// 縛りは 2 段。形（https・fragment/userinfo なし）は登録時と同じ関数を通す。ホストは
/// **その client 自身の redirect_uris のホスト集合**に閉じる——管理画面には IAT が無く
/// allowed_redirect_hosts を参照できないので、代わりに「登録済みの redirect と同じ
/// ホストにしか戻せない」で塞ぐ。これで admin 経由の口が DCR 経由より広くならない。
///
/// 書き戻しは CAS。読んでから書くまでに別の更新が入ったら 409 で返し、やり直させる。
pub(super) async fn client_set_post_logout(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
    Form(form): Form<PostLogoutForm>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let uris: Vec<String> = form
        .post_logout_redirect_uris
        .split(['\n', '\r'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let (mut client, update_time) =
        match crate::dcr_store::load_client_with_version(fs, &client_id).await {
            Ok(Some(x)) => x,
            Ok(None) => {
                return text(
                    StatusCode::NOT_FOUND,
                    Lang::from_headers(&headers),
                    "[[Client not found]]",
                );
            }
            Err(e) => {
                return server_error(
                    Lang::from_headers(&headers),
                    "client_set_post_logout load",
                    &e,
                );
            }
        };
    if let Err(e) = crate::dcr::check_admin_post_logout_uris(&uris, &client.redirect_uris) {
        let lang = Lang::from_headers(&headers);
        let msg = match e {
            crate::dcr::PostLogoutUriError::BadForm(uri) => localize(
                "[[A return address must use https and must not contain a fragment or user info: {uri}]]",
                lang,
            )
            .replace("{uri}", &uri),
            crate::dcr::PostLogoutUriError::ForeignHost(host) => localize(
                "[[A return address must be on the host of a redirect_uri of this client: {host}]]",
                lang,
            )
            .replace("{host}", &host),
        };
        return (StatusCode::BAD_REQUEST, msg).into_response();
    }
    client.post_logout_redirect_uris = uris.clone();
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "set_post_logout_redirect_uris",
        &client_id,
        &uris.join(" "),
    )
    .await
    {
        Ok(r) => r,
        Err(e) => {
            return audit_unavailable(Lang::from_headers(&headers), "client_set_post_logout", &e);
        }
    };
    let r = crate::dcr_store::put_client_if_unchanged(fs, &client, &update_time).await;
    crate::audit_log::finish_cas(fs, rec, &r).await;
    match r {
        Ok(true) => {}
        Ok(false) => {
            return text(
                StatusCode::CONFLICT,
                Lang::from_headers(&headers),
                "[[This client was changed by another update. Reopen it and try again.]]",
            );
        }
        Err(e) => return server_error(Lang::from_headers(&headers), "client_set_post_logout", &e),
    }
    redirect(&p, &format!("/admin/clients/{client_id}"))
}

#[derive(serde::Deserialize)]
pub(super) struct InitiateLoginForm {
    initiate_login_uri: String,
}

/// 既存クライアントのログインの入口（initiate_login_uri）を差し替える。空なら外す。
/// 期限切れのログイン画面が利用者をここへ送るので、縛りは戻り先と同じ（https・
/// その client 自身の redirect_uris のホスト内）。書き戻しは CAS。
pub(super) async fn client_set_initiate_login(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
    Form(form): Form<InitiateLoginForm>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let uri = Some(form.initiate_login_uri.trim().to_string()).filter(|u| !u.is_empty());

    let (mut client, update_time) =
        match crate::dcr_store::load_client_with_version(fs, &client_id).await {
            Ok(Some(x)) => x,
            Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[Client not found]]"),
            Err(e) => return server_error(lang, "client_set_initiate_login load", &e),
        };
    if let Some(u) = &uri
        && let Err(e) =
            crate::dcr::check_admin_post_logout_uris(std::slice::from_ref(u), &client.redirect_uris)
    {
        let msg = match e {
            crate::dcr::PostLogoutUriError::BadForm(uri) => localize(
                "[[A sign-in start address must use https and must not contain a fragment or user info: {uri}]]",
                lang,
            )
            .replace("{uri}", &uri),
            crate::dcr::PostLogoutUriError::ForeignHost(host) => localize(
                "[[A sign-in start address must be on the host of a redirect_uri of this client: {host}]]",
                lang,
            )
            .replace("{host}", &host),
        };
        return (StatusCode::BAD_REQUEST, msg).into_response();
    }
    client.initiate_login_uri = uri.clone();
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "set_initiate_login_uri",
        &client_id,
        uri.as_deref().unwrap_or(""),
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return audit_unavailable(lang, "client_set_initiate_login", &e),
    };
    let r = crate::dcr_store::put_client_if_unchanged(fs, &client, &update_time).await;
    crate::audit_log::finish_cas(fs, rec, &r).await;
    match r {
        Ok(true) => {}
        Ok(false) => {
            return text(
                StatusCode::CONFLICT,
                lang,
                "[[This client was changed by another update. Reopen it and try again.]]",
            );
        }
        Err(e) => return server_error(lang, "client_set_initiate_login", &e),
    }
    redirect(&p, &format!("/admin/clients/{client_id}"))
}

/// client_secret_basic で入る client か。空は RFC 7591 §2 の既定（client_secret_basic）とみなす（client_auth.rs と同じ読み）。
fn signs_in_with_secret(c: &crate::model::Client) -> bool {
    matches!(
        c.token_endpoint_auth_method.as_str(),
        "client_secret_basic" | ""
    )
}

/// 秘密で入らない client（private_key_jwt・none）に残った client_secret を消す。秘密を読むのは
/// client_secret_basic の照合だけなので、ほかの方式の client の秘密は使われない。basic の client では断る
/// （消すと入れなくなる）。秘密が無ければ何も変えない。書き戻しは CAS。
pub(super) async fn client_clear_secret(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let (mut client, update_time) =
        match crate::dcr_store::load_client_with_version(fs, &client_id).await {
            Ok(Some(x)) => x,
            Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[Client not found]]"),
            Err(e) => return server_error(lang, "client_clear_secret load", &e),
        };
    if signs_in_with_secret(&client) {
        return text(
            StatusCode::BAD_REQUEST,
            lang,
            "[[This client signs in with its secret (client_secret_basic), so its secret cannot be removed.]]",
        );
    }
    if client.client_secret.is_none() {
        return redirect(&p, &format!("/admin/clients/{client_id}"));
    }
    client.client_secret = None;
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "clear_client_secret",
        &client_id,
        &client.token_endpoint_auth_method,
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return audit_unavailable(lang, "client_clear_secret", &e),
    };
    let r = crate::dcr_store::put_client_if_unchanged(fs, &client, &update_time).await;
    crate::audit_log::finish_cas(fs, rec, &r).await;
    match r {
        Ok(true) => {}
        Ok(false) => {
            return text(
                StatusCode::CONFLICT,
                lang,
                "[[This client was changed by another update. Reopen it and try again.]]",
            );
        }
        Err(e) => return server_error(lang, "client_clear_secret", &e),
    }
    redirect(&p, &format!("/admin/clients/{client_id}"))
}

#[derive(serde::Deserialize)]
pub(super) struct RequireParForm {
    require_par: String,
}

/// 既存クライアントの require_par（PAR を経ない /authorize を断る）を切り替える。値は true か false。
/// 今と同じ値なら何も変えない。書き戻しは CAS。
pub(super) async fn client_set_require_par(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
    Form(form): Form<RequireParForm>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let require_par = match form.require_par.as_str() {
        "true" => true,
        "false" => false,
        _ => {
            return text(
                StatusCode::BAD_REQUEST,
                lang,
                "[[require_par must be true or false.]]",
            );
        }
    };
    let (mut client, update_time) =
        match crate::dcr_store::load_client_with_version(fs, &client_id).await {
            Ok(Some(x)) => x,
            Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[Client not found]]"),
            Err(e) => return server_error(lang, "client_set_require_par load", &e),
        };
    if client.require_par == require_par {
        return redirect(&p, &format!("/admin/clients/{client_id}"));
    }
    client.require_par = require_par;
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "set_require_par",
        &client_id,
        if require_par { "true" } else { "false" },
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return audit_unavailable(lang, "client_set_require_par", &e),
    };
    let r = crate::dcr_store::put_client_if_unchanged(fs, &client, &update_time).await;
    crate::audit_log::finish_cas(fs, rec, &r).await;
    match r {
        Ok(true) => {}
        Ok(false) => {
            return text(
                StatusCode::CONFLICT,
                lang,
                "[[This client was changed by another update. Reopen it and try again.]]",
            );
        }
        Err(e) => return server_error(lang, "client_set_require_par", &e),
    }
    redirect(&p, &format!("/admin/clients/{client_id}"))
}

#[derive(serde::Deserialize)]
pub(super) struct DpopBoundForm {
    dpop_bound: String,
}

/// 既存クライアントの dpop_bound（token 口で DPoP の proof を必須にする）を切り替える。値は true か false。
/// 今と同じ値なら何も変えない。書き戻しは CAS。
pub(super) async fn client_set_dpop_bound(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
    Form(form): Form<DpopBoundForm>,
) -> Response {
    let lang = Lang::from_headers(&headers);
    let (viewer, fs) = match require_admin_fs(&p, &jar, lang).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let dpop_bound = match form.dpop_bound.as_str() {
        "true" => true,
        "false" => false,
        _ => {
            return text(
                StatusCode::BAD_REQUEST,
                lang,
                "[[dpop_bound must be true or false.]]",
            );
        }
    };
    let (mut client, update_time) =
        match crate::dcr_store::load_client_with_version(fs, &client_id).await {
            Ok(Some(x)) => x,
            Ok(None) => return text(StatusCode::NOT_FOUND, lang, "[[Client not found]]"),
            Err(e) => return server_error(lang, "client_set_dpop_bound load", &e),
        };
    if client.dpop_bound == dpop_bound {
        return redirect(&p, &format!("/admin/clients/{client_id}"));
    }
    client.dpop_bound = dpop_bound;
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "set_dpop_bound",
        &client_id,
        if dpop_bound { "true" } else { "false" },
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return audit_unavailable(lang, "client_set_dpop_bound", &e),
    };
    let r = crate::dcr_store::put_client_if_unchanged(fs, &client, &update_time).await;
    crate::audit_log::finish_cas(fs, rec, &r).await;
    match r {
        Ok(true) => {}
        Ok(false) => {
            return text(
                StatusCode::CONFLICT,
                lang,
                "[[This client was changed by another update. Reopen it and try again.]]",
            );
        }
        Err(e) => return server_error(lang, "client_set_dpop_bound", &e),
    }
    redirect(&p, &format!("/admin/clients/{client_id}"))
}

pub(super) async fn client_revoke(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(client_id): Path<String>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let rec = match crate::audit_log::begin(fs, &viewer, "revoke_client", &client_id, "").await {
        Ok(r) => r,
        Err(e) => return audit_unavailable(Lang::from_headers(&headers), "client_revoke", &e),
    };
    let r = crate::dcr_store::revoke_client(fs, &client_id).await;
    crate::audit_log::finish_removal(fs, rec, &r).await;
    if let Err(e) = r {
        return server_error(Lang::from_headers(&headers), "client_revoke", &e);
    }
    redirect(&p, "/admin/clients")
}

/* ===== IAT管理 ===== */

pub(super) async fn iats_pending_list(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let (_viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let mut iats = match crate::dcr_store::list_pending_iats(fs).await {
        Ok(i) => i,
        Err(e) => return server_error(Lang::from_headers(&headers), "iats_pending_list", &e),
    };
    iats.sort_by_key(|a| std::cmp::Reverse(a.expires_at));
    let now_secs = now();

    let rows: String = iats
        .iter()
        .map(|iat| {
            let expired = iat.expires_at < now_secs;
            let badge = if expired {
                r#"<span class="badge badge-warn">[[Expired]]</span>"#
            } else {
                r#"<span class="badge badge-ok">[[Unused]]</span>"#
            };
            format!(
                r#"<tr><td><code>{hash}&hellip;</code></td><td>{profile}</td><td>{hosts}</td><td>{grants}</td><td>{badge}{reusable}</td>
<td><form method="post" action="{revoke}" onsubmit="return confirm('[[Discard this IAT?]]')">
<input type="hidden" name="update_time" value="{update_time}">
<button class="btn btn-danger" type="submit">[[Discard]]</button></form></td></tr>"#,
                hash = esc(&iat.hash[..iat.hash.len().min(16)]),
                profile = profile_display(iat.constraints.profile),
                hosts = esc(&iat.constraints.allowed_redirect_hosts.join(", ")),
                grants = esc(&iat.constraints.allowed_grant_types.join(", ")),
                reusable = if iat.reusable { " <span class=\"badge\">[[Reusable]]</span>" } else { "" },
                revoke = esc(&p.path(&format!("/admin/iats/{}/revoke", iat.hash))),
                update_time = esc(&iat.update_time),
            )
        })
        .collect();

    let body = format!(
        r#"<h1>{heading}</h1><p><a class="btn" href="{mint_link}">+ [[New mint]]</a></p>
<table><tr><th>[[Hash]]</th><th>[[Client profile]]</th><th>[[Redirect hosts]]</th><th>[[Grant types]]</th><th>[[Status]]</th><th></th></tr>{rows}</table>"#,
        heading = localize("[[Unused IATs ({n})]]", Lang::from_headers(&headers))
            .replace("{n}", &iats.len().to_string()),
        mint_link = esc(&p.path("/admin/iats/new")),
    );
    page(&p, Lang::from_headers(&headers), "[[Unused IATs]]", &body).into_response()
}

/// 監査ログに残す識別子。画面に出すのは `profile_display`。
fn profile_label(profile: crate::dcr::ClientProfile) -> &'static str {
    match profile {
        crate::dcr::ClientProfile::Public => "public",
        crate::dcr::ClientProfile::ConfidentialSecret => "confidential-secret",
        crate::dcr::ClientProfile::ConfidentialKey => "confidential-key",
    }
}

fn profile_display(profile: crate::dcr::ClientProfile) -> &'static str {
    match profile {
        crate::dcr::ClientProfile::Public => "[[Public (none)]]",
        crate::dcr::ClientProfile::ConfidentialSecret => {
            "[[Confidential Secret (client_secret_basic)]]"
        }
        crate::dcr::ClientProfile::ConfidentialKey => {
            "[[Confidential Key (private_key_jwt, FAPI2 equivalent)]]"
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct IatRevokeForm {
    /// 一覧表示(list_pending_iats)が返した updateTime をそのまま隠しフィールド経由で受け取る。
    /// ここで peek_iat による再取得はしない(CASに使うだけの不透明な値であり、一覧表示後に
    /// 別操作で更新されていれば単に consume_iat が false を返すだけで安全に失敗する)。
    update_time: String,
}

pub(super) async fn iat_revoke(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(hash): Path<String>,
    Form(form): Form<IatRevokeForm>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let rec = match crate::audit_log::begin(fs, &viewer, "revoke_iat", &hash, "").await {
        Ok(r) => r,
        Err(e) => return audit_unavailable(Lang::from_headers(&headers), "iat_revoke", &e),
    };
    // Ok(false) は、既に消費/失効済み、または一覧表示後に別操作で更新された。冪等に成功扱いでよい。
    let r = crate::dcr_store::consume_iat(fs, &hash, &form.update_time).await;
    crate::audit_log::finish_removal(fs, rec, &r).await;
    if let Err(e) = r {
        return server_error(Lang::from_headers(&headers), "iat_revoke: consume", &e);
    }
    redirect(&p, "/admin/iats")
}

pub(super) async fn iat_mint_form(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    if let Err(r) = require_admin(&p, &jar, Lang::from_headers(&headers)).await {
        return r;
    }
    let action = esc(&p.path("/admin/iats/new"));
    let body = format!(
        r#"<h1>[[Mint a new IAT]]</h1>
<form method="post" action="{action}">
<label>[[Client profile]]</label>
<label style="font-weight:normal"><input type="radio" name="profile" value="confidential-key" checked> [[Confidential Key (private_key_jwt, FAPI2 equivalent)]]</label>
<label style="font-weight:normal"><input type="radio" name="profile" value="confidential-secret"> [[Confidential Secret (client_secret_basic)]]</label>
<label style="font-weight:normal"><input type="radio" name="profile" value="public"> [[Public (none)]]</label>
<label>[[Allowed redirect hosts (one per line or comma-separated; at least one required)]]</label>
<textarea name="redirect_hosts" rows="3" required placeholder="rp.example.com"></textarea>
<label>[[Allowed grant_type (default: authorization_code, refresh_token)]]</label>
<input name="grant_types" placeholder="authorization_code, refresh_token">
<label>[[Expires in (hours)]]</label>
<input name="ttl_hours" type="number" value="24" min="1">
<button class="btn" type="submit">[[Mint]]</button>
</form>"#,
    );
    page(
        &p,
        Lang::from_headers(&headers),
        "[[Mint a new IAT]]",
        &body,
    )
    .into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct IatMintForm {
    profile: String,
    redirect_hosts: String,
    #[serde(default)]
    grant_types: String,
    ttl_hours: u64,
}

pub(super) async fn iat_mint_submit(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Form(form): Form<IatMintForm>,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };

    let profile = match form.profile.as_str() {
        "public" => crate::dcr::ClientProfile::Public,
        "confidential-secret" => crate::dcr::ClientProfile::ConfidentialSecret,
        "confidential-key" => crate::dcr::ClientProfile::ConfidentialKey,
        _ => {
            return text(
                StatusCode::BAD_REQUEST,
                Lang::from_headers(&headers),
                "[[Choose a client profile]]",
            );
        }
    };
    let hosts: Vec<String> = form
        .redirect_hosts
        .split([',', '\n', '\r'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if hosts.is_empty() {
        return text(
            StatusCode::BAD_REQUEST,
            Lang::from_headers(&headers),
            "[[Specify at least one redirect host]]",
        );
    }
    let mut grants: Vec<String> = form
        .grant_types
        .split([',', '\n', '\r', ' '])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if grants.is_empty() {
        grants = vec!["authorization_code".into(), "refresh_token".into()];
    }
    // 365日を超える値やu64乗算がオーバーフローしうる極端な値を弾く(下のcheckedはその防波堤)。
    const MAX_TTL_HOURS: u64 = 24 * 365;
    if form.ttl_hours == 0 || form.ttl_hours > MAX_TTL_HOURS {
        let msg = localize(
            "[[ttl_hours must be between 1 and {max} (365 days)]]",
            Lang::from_headers(&headers),
        );
        return (
            StatusCode::BAD_REQUEST,
            msg.replace("{max}", &MAX_TTL_HOURS.to_string()),
        )
            .into_response();
    }

    let constraints = crate::dcr::IatConstraints {
        allowed_redirect_hosts: hosts.clone(),
        allowed_grant_types: grants.clone(),
        profile,
    };
    let (raw, hash) = crate::dcr::gen_random_token();
    let expires_at = match form
        .ttl_hours
        .checked_mul(3600)
        .and_then(|secs| now().checked_add(secs))
    {
        Some(v) => v,
        None => {
            return text(
                StatusCode::BAD_REQUEST,
                Lang::from_headers(&headers),
                "[[ttl_hours is too large]]",
            );
        }
    };
    let rec = match crate::audit_log::begin(
        fs,
        &viewer,
        "mint_iat",
        &hash,
        &format!(
            "profile={} hosts={} grants={} ttl_hours={}",
            profile_label(profile),
            hosts.join(","),
            grants.join(","),
            form.ttl_hours,
        ),
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return audit_unavailable(Lang::from_headers(&headers), "iat_mint_submit", &e),
    };
    if let Err(e) = crate::dcr_store::put_iat(fs, &hash, &constraints, expires_at, false).await {
        crate::audit_log::finish(fs, rec, Outcome::Failed, &e).await;
        return server_error(Lang::from_headers(&headers), "iat_mint_submit: put_iat", &e);
    }
    crate::audit_log::finish(fs, rec, Outcome::Done, "").await;

    // 生トークンはURL(クエリ含む)に一切載せず、一時Firestoreドキュメント経由で一度だけ表示する
    // （ブラウザ履歴・アクセスログ・Refererに残さないため）。flash_id はトークンのハッシュとは
    // 無関係な別のCSPRNG値（gen_random_tokenの「生」側を流用し、対応するハッシュは捨てる）。
    let (flash_id, _unused_hash) = crate::dcr::gen_random_token();
    let flash_expires_at = now() + 300;
    if let Err(e) = fs
        .set_doc(
            "adminIatFlash",
            &flash_id,
            serde_json::json!({
                "raw_token": crate::firestore::s(&raw),
                "expires_at": crate::firestore::int(flash_expires_at),
                "minted_by": crate::firestore::s(&viewer),
            }),
        )
        .await
    {
        tracing::error!("iat_mint_submit: flash write failed: {e}");
        let msg = localize(
            "[[The IAT was issued (hash={hash}), but the raw token cannot be shown because saving it for display failed.]]",
            Lang::from_headers(&headers),
        );
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            msg.replace("{hash}", &hash),
        )
            .into_response();
    }
    redirect(&p, &format!("/admin/iats/flash/{flash_id}"))
}

/// 生の IAT を載せる画面なので、ブラウザにも途中の cache にも残させない。
pub(super) async fn iat_show_once(
    State(p): State<Arc<Provider>>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(flash_id): Path<String>,
) -> Response {
    let mut resp = show_iat_once(p, headers, jar, flash_id).await;
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    resp
}

async fn show_iat_once(
    p: Arc<Provider>,
    headers: HeaderMap,
    jar: CookieJar,
    flash_id: String,
) -> Response {
    let (viewer, fs) = match require_admin_fs(&p, &jar, Lang::from_headers(&headers)).await {
        Ok(x) => x,
        Err(r) => return r,
    };

    // 発行した管理者にだけ、一度だけ表示する。ほかの管理者には表示済みと同じ画面を返し、消費もさせない。
    // updateTime の CAS 削除に勝った 1 つの要求だけが生トークンを受け取る（多重タブでも 1 回）。
    let taken = match fs
        .get_doc_with_update_time("adminIatFlash", &flash_id)
        .await
    {
        Ok(Some((fields, update_time)))
            if crate::firestore::field_str(&fields, "minted_by") == Some(viewer.as_str()) =>
        {
            fs.delete_doc_if_unchanged("adminIatFlash", &flash_id, &update_time)
                .await
                .map(|won| won.then_some(fields))
        }
        Ok(_) => Ok(None),
        Err(e) => Err(e),
    };
    let fields = match taken {
        Ok(Some(f)) => f,
        Ok(None) => {
            return page(
                &p,
                Lang::from_headers(&headers),
                "[[Already shown]]",
                "<h1>[[Already shown]]</h1><p>[[This token was already shown or has expired. Mint a new one.]]</p>",
            )
            .into_response()
        }
        Err(e) => return server_error(Lang::from_headers(&headers), "iat_show_once", &e),
    };
    let expires_at = crate::firestore::field_u64(&fields, "expires_at").unwrap_or(0);
    if expires_at < now() {
        return page(
            &p,
            Lang::from_headers(&headers),
            "[[Expired]]",
            "<h1>[[Expired]]</h1><p>[[It took too long to show it. Mint a new one.]]</p>",
        )
        .into_response();
    }
    let raw = crate::firestore::field_str(&fields, "raw_token").unwrap_or("");
    let body = format!(
        r#"<h1>[[IAT issued]]</h1>
<p style="color:#c5221f;font-weight:600">[[This screen is shown only once. Copy the token now.]]</p>
<input type="text" readonly value="{raw}" onclick="this.select()" style="font-family:monospace">
<p><a href="{iats}">&larr; [[Back to the list]]</a></p>"#,
        raw = esc(raw),
        iats = esc(&p.path("/admin/iats")),
    );
    page(
        &p,
        Lang::from_headers(&headers),
        "[[IAT issuance complete]]",
        &body,
    )
    .into_response()
}

#[cfg(all(test, feature = "gcp"))]
mod tests {
    use super::*;
    use crate::firestore::fake_firestore;
    use crate::model::Session;

    /// Firestore(fake) + FirestoreStore を配線した Provider。require_admin は
    /// session_account(Store経由)とadmin_store(Firestore経由)の両方を必要とするため、
    /// MemoryStoreのままでは admins/{account_id} を検証できない。
    async fn provider_with_firestore() -> (Provider, std::sync::Arc<crate::firestore::Firestore>) {
        let (host, _state) = fake_firestore::spawn().await;
        let fs = std::sync::Arc::new(crate::firestore::Firestore::new_for_test("proj", host));
        let p = Provider::new("http://localhost:8080".to_string())
            .with_firestore(fs.clone())
            .with_store(std::sync::Arc::new(
                crate::firestore_store::FirestoreStore::new(fs.clone()),
            ));
        (p, fs)
    }

    async fn login_as(p: &Provider, account_id: &str) -> CookieJar {
        let sid = uuid::Uuid::new_v4().to_string();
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

    #[tokio::test]
    async fn require_admin_sends_a_signed_out_visitor_to_the_sign_in_page() {
        let (p, _fs) = provider_with_firestore().await;
        let err = require_admin(&p, &CookieJar::default(), Lang::En)
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::SEE_OTHER);
        let loc = err
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(loc, "/?next=admin");
    }

    #[tokio::test]
    async fn a_signed_out_admin_url_lands_on_the_sign_in_page_with_the_return_mark() {
        for (base, path, expected) in [
            ("/oidc", "/oidc/admin/users", "/oidc?next=admin"),
            ("", "/admin/users", "/?next=admin"),
        ] {
            let (p, _fs) = provider_with_firestore().await;
            let app = router(p.with_base_path(base));
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
            let client = reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap();
            let resp = client
                .get(format!("http://{addr}{path}"))
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status().as_u16(), 303, "{base:?}");
            let loc = resp.headers()["location"].to_str().unwrap().to_string();
            assert_eq!(loc, expected);
            // 転送の先でクエリが落ちずにサインイン画面が出る。
            let page = client
                .get(format!("http://{addr}{loc}"))
                .send()
                .await
                .unwrap();
            assert_eq!(page.status().as_u16(), 200, "{base:?}");
            assert!(
                page.text().await.unwrap().contains("NEXT==='admin'"),
                "{base:?}"
            );
            // JSON の疎通確認の口は転送せずに 401。
            let whoami = client
                .get(format!(
                    "http://{addr}{}",
                    path.replace("/users", "/whoami")
                ))
                .send()
                .await
                .unwrap();
            assert_eq!(whoami.status().as_u16(), 401, "{base:?}");
        }
    }

    /// ログインしていない人が管理画面を開くと、?next=admin を付けて入口へ送り、入口の画面はその印を残す。
    #[tokio::test]
    async fn a_signed_out_visitor_to_the_admin_console_is_sent_to_the_entry_with_next_admin() {
        let (p, _fs) = provider_with_firestore().await;
        let app = router(p);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let resp = client
            .get(format!("http://{addr}/admin"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 303);
        assert_eq!(resp.headers()["location"], "/?next=admin");
        let entry = client
            .get(format!("http://{addr}/?next=admin"))
            .send()
            .await
            .unwrap();
        assert_eq!(entry.status().as_u16(), 200);
        assert!(entry.text().await.unwrap().contains(
            "const NEXT=new URLSearchParams(location.search).get('next');if(NEXT==='admin'||NEXT==='ciba')sessionStorage.setItem('next',NEXT);"
        ));
    }

    #[tokio::test]
    async fn the_profile_page_returns_to_the_admin_console_only_after_the_code_is_exchanged() {
        let html = crate::web::pages::demo_callback(
            State(Arc::new(Provider::new(
                "https://idp.example/oidc".to_string(),
            ))),
            HeaderMap::new(),
        )
        .await
        .0;
        let exchange = html
            .find("grant_type:'authorization_code'")
            .expect("コードの引き換えがある");
        let back = html
            .find("if(next==='admin'||next==='ciba'){sessionStorage.removeItem('next');location.replace(ISSUER+'/'+next);return;}")
            .expect("管理画面・承認の画面へ戻す行がある");
        assert!(exchange < back);
        assert!(html.contains("if(q.get('error')){sessionStorage.removeItem('next');"));
    }

    #[tokio::test]
    async fn require_admin_403_when_logged_in_but_not_admin() {
        let (p, _fs) = provider_with_firestore().await;
        let jar = login_as(&p, "acc-nonadmin").await;
        let err = require_admin(&p, &jar, Lang::En).await.unwrap_err();
        assert_eq!(err.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn require_admin_ok_when_admin() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        let jar = login_as(&p, "acc-admin").await;
        let account_id = require_admin(&p, &jar, Lang::En).await.unwrap();
        assert_eq!(account_id, "acc-admin");
    }

    /// 全部の端末からのログアウトの時刻以前の session（失効の後に残ったもの）では、管理画面も CIBA の承認の一覧も
    /// 開けない（凍結・削除・IAT の発行や binding_message を見せない）。後にサインインした session は使える。
    #[tokio::test]
    async fn a_session_from_before_signing_out_everywhere_opens_neither_admin_nor_ciba() {
        let (p, fs) = provider_with_firestore().await;
        let outcome = crate::webauthn::RegOutcome {
            credential_id: "cred-a".into(),
            pub_x: "x".into(),
            pub_y: "y".into(),
            sign_count: 0,
            aaguid: String::new(),
        };
        crate::registration::save_credential(&*fs, "a@example.com", "acc-admin", &outcome)
            .await
            .unwrap();
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        // 時刻は秒で、ログアウトと同じ秒の session は無効。待たずに前後を作るため、ログアウトの時刻を 5 秒前に置く。
        fs.update_field(
            "accounts",
            "a@example.com",
            crate::registration::SIGNED_OUT_BEFORE,
            crate::firestore::ts(&crate::firestore::rfc3339(super::super::now() - 5)),
        )
        .await
        .unwrap();
        let p = std::sync::Arc::new(p);
        let session = |auth_time: u64| {
            let p = p.clone();
            async move {
                let sid = uuid::Uuid::new_v4().to_string();
                p.store
                    .save_session(Session {
                        sid: sid.clone(),
                        account_id: "acc-admin".into(),
                        auth_time,
                    })
                    .await
                    .unwrap();
                CookieJar::default().add(Cookie::new(SID_COOKIE, sid))
            }
        };
        let ciba_page = |jar: CookieJar| {
            let p = p.clone();
            async move {
                let r = super::super::ciba::ciba_pending(State(p), HeaderMap::new(), jar).await;
                let body = axum::body::to_bytes(r.into_body(), usize::MAX)
                    .await
                    .unwrap();
                String::from_utf8(body.to_vec()).unwrap()
            }
        };

        let stale = session(super::super::now() - 10).await;
        let err = require_admin(&p, &stale, Lang::En).await.unwrap_err();
        assert_eq!(err.status(), StatusCode::SEE_OTHER);
        // 承認の画面は session があるときも、401 のための案内を隠して持つ。見出しの有無で分ける。
        let page = ciba_page(stale).await;
        assert!(page.contains("Please sign in again to approve."));
        assert!(!page.contains("<h1>CIBA approval</h1>"));

        let fresh = session(super::super::now()).await;
        assert_eq!(
            require_admin(&p, &fresh, Lang::En).await.unwrap(),
            "acc-admin"
        );
        assert!(ciba_page(fresh).await.contains("<h1>CIBA approval</h1>"));
    }

    #[tokio::test]
    async fn require_admin_503_when_firestore_not_configured() {
        // firestore を配線しない Provider::new の既定(MemoryStore)にセッションだけ張る。
        // session_account自体はStore経由で成立するため、この場合だけ確実に
        // firestore=Noneの分岐(503)を踏む(セッション自体が無ければ401で先に落ちてしまう)。
        let p = Provider::new("http://localhost:8080".to_string());
        let jar = login_as(&p, "acc-x").await;
        let err = require_admin(&p, &jar, Lang::En).await.unwrap_err();
        assert_eq!(err.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    // 実 Firestore エミュレータの updateTime CAS は壊れており(admin_store::grant_admin/
    // revoke_admin は CAS で書く)、emulator_tests.rs 側では検証できない。fake_firestore は
    // CAS を正しく実装しているため、ここで直接ハンドラを叩いて検証する。
    #[tokio::test]
    async fn user_revoke_admin_self_returns_completion_page_instead_of_redirect_that_would_403() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-self", "cli")
            .await
            .unwrap();
        crate::admin_store::grant_admin(&*fs, "acc-other", "cli")
            .await
            .unwrap();
        let jar = login_as(&p, "acc-self").await;
        let p = Arc::new(p);
        let resp = user_revoke_admin(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-self".to_string()),
        )
        .await;
        // /admin/users/{account_id} へ303リダイレクトすると、直後の require_admin が
        // 403で弾く(自分はもう管理者ではない)。管理画面外の200完了ページで終える。
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(
            !crate::admin_store::is_admin(&*fs, "acc-self")
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn user_revoke_admin_other_still_redirects_to_detail_page() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-self", "cli")
            .await
            .unwrap();
        crate::admin_store::grant_admin(&*fs, "acc-other", "cli")
            .await
            .unwrap();
        let jar = login_as(&p, "acc-self").await;
        let p = Arc::new(p);
        let resp = user_revoke_admin(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-other".to_string()),
        )
        .await;
        assert!(resp.status().is_redirection());
        let loc = resp
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(loc.ends_with("/admin/users/acc-other"), "{loc}");
    }

    async fn register(
        fs: &dyn crate::document_store::DocumentStore,
        email: &str,
        account_id: &str,
    ) {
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

    #[tokio::test]
    async fn user_delete_needs_a_frozen_non_admin_account_and_returns_to_the_list() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        crate::admin_store::grant_admin(&*fs, "acc-other-admin", "cli")
            .await
            .unwrap();
        register(&*fs, "u@example.com", "acc-u").await;
        register(&*fs, "boss@example.com", "acc-other-admin").await;
        let p = Arc::new(p);

        let jar = login_as(&p, "acc-admin").await;
        let active = user_delete(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-u".to_string()),
        )
        .await;
        assert_eq!(
            active.status(),
            StatusCode::CONFLICT,
            "凍結していないアカウントは消さない"
        );
        assert!(
            crate::registration::get_account(&*fs, "u@example.com")
                .await
                .unwrap()
                .is_some()
        );

        crate::account_admin::disable_account(
            &*fs,
            &crate::firestore_store::FirestoreStore::new(fs.clone()),
            "cli",
            "boss@example.com",
        )
        .await
        .unwrap();
        let jar = login_as(&p, "acc-admin").await;
        let admin = user_delete(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-other-admin".to_string()),
        )
        .await;
        assert_eq!(admin.status(), StatusCode::CONFLICT, "管理者は消さない");

        crate::account_admin::disable_account(
            &*fs,
            &crate::firestore_store::FirestoreStore::new(fs.clone()),
            "cli",
            "u@example.com",
        )
        .await
        .unwrap();
        let jar = login_as(&p, "acc-admin").await;
        let resp = user_delete(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-u".to_string()),
        )
        .await;
        assert!(resp.status().is_redirection());
        assert_eq!(
            resp.headers().get(header::LOCATION).unwrap(),
            "/admin/users"
        );
        assert!(
            crate::registration::get_account(&*fs, "u@example.com")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            crate::registration::find_email_by_account_id(&*fs, "acc-u")
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn the_raw_iat_is_shown_to_only_one_of_two_concurrent_views() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "admin-1", "test")
            .await
            .unwrap();
        let jar = login_as(&p, "admin-1").await;
        let expires = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 300;
        fs.set_doc(
            "adminIatFlash",
            "F1",
            serde_json::json!({
                "raw_token": crate::firestore::s("RAW-IAT"),
                "expires_at": crate::firestore::int(expires),
                "minted_by": crate::firestore::s("admin-1"),
            }),
        )
        .await
        .unwrap();
        let p = Arc::new(p);
        let view = || {
            iat_show_once(
                State(p.clone()),
                HeaderMap::new(),
                jar.clone(),
                Path("F1".to_string()),
            )
        };
        let (a, b) = tokio::join!(view(), view());
        let mut shown = 0;
        for r in [a, b] {
            assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
            let body = axum::body::to_bytes(r.into_body(), usize::MAX)
                .await
                .unwrap();
            if String::from_utf8_lossy(&body).contains("RAW-IAT") {
                shown += 1;
            }
        }
        assert_eq!(shown, 1);
    }

    /// 管理者は自分のアカウントを凍結できない（直接 POST しても 403 で、凍結されない）。ほかの人は凍結できる。
    #[tokio::test]
    async fn an_admin_cannot_disable_their_own_account() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        register(&*fs, "admin@example.com", "acc-admin").await;
        register(&*fs, "u@example.com", "acc-u").await;
        let p = Arc::new(p);
        let disable = |id: &str| {
            let (p, id) = (p.clone(), id.to_string());
            async move {
                let jar = login_as(&p, "acc-admin").await;
                user_disable(State(p), HeaderMap::new(), jar, Path(id))
                    .await
                    .status()
            }
        };
        let disabled = |email: &'static str| {
            let fs = fs.clone();
            async move {
                crate::registration::get_account(&*fs, email)
                    .await
                    .unwrap()
                    .unwrap()
                    .disabled
            }
        };

        assert_eq!(disable("acc-admin").await, StatusCode::FORBIDDEN);
        assert!(!disabled("admin@example.com").await, "自分を凍結できた");
        assert_eq!(disable("acc-u").await, StatusCode::SEE_OTHER);
        assert!(disabled("u@example.com").await);
    }

    /// 「パスキーだけ削除」は、自分と管理者には使えない。ふつうの人には使え、詳細へ戻る。
    #[tokio::test]
    async fn delete_passkeys_refuses_self_and_admins() {
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        crate::admin_store::grant_admin(&*fs, "acc-other-admin", "cli")
            .await
            .unwrap();
        register(&*fs, "admin@example.com", "acc-admin").await;
        register(&*fs, "boss@example.com", "acc-other-admin").await;
        register(&*fs, "u@example.com", "acc-u").await;
        let p = Arc::new(p);
        let call = |id: &str| {
            let (p, id) = (p.clone(), id.to_string());
            async move {
                let jar = login_as(&p, "acc-admin").await;
                user_delete_passkeys(State(p), HeaderMap::new(), jar, Path(id))
                    .await
                    .status()
            }
        };
        assert_eq!(call("acc-admin").await, StatusCode::CONFLICT);
        assert_eq!(call("acc-other-admin").await, StatusCode::CONFLICT);
        assert!(
            crate::registration::has_passkey(&*fs, "boss@example.com")
                .await
                .unwrap()
        );
        assert_eq!(call("acc-u").await, StatusCode::SEE_OTHER);
        assert!(
            !crate::registration::has_passkey(&*fs, "u@example.com")
                .await
                .unwrap()
        );
    }

    /// 管理者の「すべての端末からログアウト」は、その人の session・access token・refresh token を消し、
    /// ほかの人（操作した管理者を含む）のものは残す。凍結はせず、詳細へ戻る。記録の actor は管理者。
    #[tokio::test]
    async fn an_admin_signs_a_user_out_of_all_devices_without_disabling() {
        use crate::model::{AccessToken, RefreshToken};
        let (p, fs) = provider_with_firestore().await;
        crate::admin_store::grant_admin(&*fs, "acc-admin", "cli")
            .await
            .unwrap();
        register(&*fs, "u@example.com", "acc-u").await;
        let p = Arc::new(p);
        let user_jar = login_as(&p, "acc-u").await;
        let user_sid = user_jar.get(SID_COOKIE).unwrap().value().to_string();
        p.store
            .save_access_token(AccessToken {
                token: "at-u".into(),
                client_id: "c".into(),
                account_id: "acc-u".into(),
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
        p.store
            .save_refresh_token(RefreshToken {
                token: "rt-u".into(),
                client_id: "c".into(),
                account_id: "acc-u".into(),
                scope: "openid".into(),
                resource: None,
                jkt: None,
                acr: None,
                auth_time: None,
                family_id: "fam-u".into(),
                used: false,
                replaced_by: None,
            })
            .await
            .unwrap();
        let jar = login_as(&p, "acc-admin").await;
        let admin_sid = jar.get(SID_COOKIE).unwrap().value().to_string();

        let detail = user_detail(
            State(p.clone()),
            HeaderMap::new(),
            jar.clone(),
            Path("acc-u".to_string()),
        )
        .await;
        let html = String::from_utf8(
            axum::body::to_bytes(detail.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(
            html.contains(r#"action="/admin/users/acc-u/sign-out-everywhere""#),
            "{html}"
        );

        let resp = user_sign_out_everywhere(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-u".to_string()),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            resp.headers().get(header::LOCATION).unwrap(),
            "/admin/users/acc-u"
        );
        assert!(p.store.get_session(&user_sid).await.unwrap().is_none());
        assert!(p.store.get_access_token("at-u").await.unwrap().is_none());
        assert!(p.store.get_refresh_token("rt-u").await.unwrap().is_none());
        assert!(p.store.get_session(&admin_sid).await.unwrap().is_some());
        assert!(
            !crate::registration::get_account(&*fs, "u@example.com")
                .await
                .unwrap()
                .unwrap()
                .disabled
        );
        let entries = fs
            .query_eq("auditLog", "action", "sign_out_everywhere")
            .await
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            crate::firestore::field_str(&entries[0].1, "actor"),
            Some("acc-admin")
        );

        let jar = login_as(&p, "acc-admin").await;
        let missing = user_sign_out_everywhere(
            State(p.clone()),
            HeaderMap::new(),
            jar,
            Path("acc-nobody".to_string()),
        )
        .await;
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }
}
