# rust-idp index

This file and every path it points to are relative to this folder. The answering rules are in SKILL.md and answering.md.

## Which file to read for which question

- `permissions/<object>.md` (74 operations): objects × operations × permissions. "Who can do this operation?" Look the object up in "Object index" below. Permission columns: 匿名, 利用者 (自分の物), 利用者 (自分のでない物), 管理者 (自分の物), 管理者 (自分のでない物), RP (自分の物), RP (自分のでない物), 仕組み.
- `screens/<surface>.md` (42 rows): screens and menus. "Where do I do it from?"
- `settings/<name head>.md` (40 rows): settings. "What is this setting?", "What is the default?", "Which entries does it affect?" Look the name up in "Settings index" below.
- `external/<id>.md` (9 external systems, 77 external objects × operations): "Which outside systems does it connect to?", "What does it do there?", "What happens when one fails?"
- `data/<table>.md` (27 tables): "Where is it recorded?", "Which operations read or write this table?"
- `steps.md`: "To make something possible, who does what, in order?" Answer only for the goals written there.
- `details.md`: rules a test can turn red, and the promises that guard them. "Is this behavior guaranteed?"
- `nonfunctional.md`: non-functional requirements (uptime, speed, security and so on).
- `no-detail.md`: rows decided to have no requirement detail, and why.
- `legend.md`: read only when unsure what a mark or a field means.

## Object index

A word the indexes do not hold (another wording, a path name, a setting value and so on) may be searched for as text across every file in this folder.

| object | file | operations | entries |
|---|---|---|---|
| 発見の文書（.well-known/openid-configuration） | `permissions/.well-known_openid-configuration.md` | A-001 取得 | `GET /.well-known/openid-configuration` |
| 署名の公開鍵（jwks） | `permissions/jwks.md` | A-002 一覧 | `GET /jwks` |
| 認可の要求（authorize） | `permissions/authorize.md` | A-003 追加, A-004 再開する, A-005 取得, A-006 取り消す | `GET /authorize`, `GET /authorize/resume`, `GET /login/{uid}`, `GET /login/{uid}/cancel` |
| ログインの challenge（login/passkey/options） | `permissions/login_passkey_options.md` | A-007 追加 | `POST /login/{uid}/passkey/options` |
| SSO のセッション（sid） | `permissions/sid.md` | A-008 ログインして code を出す, A-014 削除, A-032 追加 | `POST /login/{uid}/passkey/verify`, `GET /end-session`, `POST /end-session`, `POST /account/signin/verify` |
| token（access・refresh・ID） | `permissions/tokens-access-refresh-id.md` | A-009 発行する | `POST /token` |
| token（access・refresh） | `permissions/tokens-access-refresh.md` | A-010 取得, A-013 失効させる | `POST /introspect`, `POST /revoke` |
| 支払いの委任（mandate） | `permissions/mandate.md` | A-011 使い切る | `POST /oauth/mandate/consume` |
| client | `permissions/client.md` | A-012 追加, A-052 一覧, A-053 取得, A-054 失効させる, A-055 更新, A-067 静的な client を移す | `POST /oauth/register`, `GET /admin/clients`, `GET /admin/clients/{client_id}`, `POST /admin/clients/{client_id}/revoke`, `revoke-client`, `POST /admin/clients/{client_id}/post-logout`, `POST /admin/clients/{client_id}/initiate-login`, `POST /admin/clients/{client_id}/clear-secret`, `POST /admin/clients/{client_id}/require-par`, `POST /admin/clients/{client_id}/dpop-bound`, `migrate-static-clients` |
| 認可の要求の預け（par） | `permissions/par.md` | A-015 追加 | `POST /par` |
| 利用者の claims（userinfo） | `permissions/userinfo.md` | A-016 取得 | `GET /userinfo`, `POST /userinfo` |
| 利用者の profile（me/profile） | `permissions/me_profile.md` | A-017 取得, A-018 更新 | `GET /me/profile`, `PUT /me/profile`, `POST /account/profile` |
| CIBA の要求（backchannel-authentication） | `permissions/backchannel-authentication.md` | A-019 追加 | `POST /backchannel-authentication` |
| CIBA の要求（ciba） | `permissions/ciba.md` | A-020 一覧, A-024 承認する, A-025 拒否する | `GET /ciba`, `GET /ciba/pending`, `POST /ciba/{auth_req_id}/approve`, `POST /ciba/{auth_req_id}/reject` |
| CIBA の要求（ciba/history） | `permissions/ciba_history.md` | A-021 一覧 | `GET /ciba/history` |
| 端末の通知先（ciba/fcm-tokens） | `permissions/ciba_fcm-tokens.md` | A-022 追加, A-073 削除 | `POST /ciba/fcm-tokens`, `DELETE /ciba/fcm-tokens` |
| CIBA の承認の challenge（ciba/passkey-options） | `permissions/ciba_passkey-options.md` | A-023 追加 | `POST /ciba/{auth_req_id}/passkey-options` |
| 登録の申し込み（signup） | `permissions/signup.md` | A-026 確かめのメールを送る, A-027 取得 | `GET /signup`, `POST /signup`, `POST /signup/email-challenge`, `GET /signup/verify`, `POST /signup/verify-email` |
| 登録の challenge（signup/passkey/options） | `permissions/signup_passkey_options.md` | A-028 追加 | `POST /signup/passkey/options` |
| アカウント | `permissions/accounts.md` | A-029 追加, A-041 止める, A-042 更新, A-043 削除, A-049 一覧, A-050 取得 | `POST /signup/passkey/verify`, `POST /accounts/disable`, `POST /admin/users/{account_id}/disable`, `disable-account`, `POST /admin/users/{account_id}/enable`, `enable-account`, `POST /admin/users/{account_id}/delete`, `GET /admin/users`, `GET /admin/users/{account_id}` |
| アカウント（account） | `permissions/account.md` | A-030 取得 | `GET /account` |
| サインインの challenge（account/signin/options） | `permissions/account_signin_options.md` | A-031 追加 | `POST /account/signin/options` |
| passkey を足す challenge（account/passkeys/options） | `permissions/account_passkeys_options.md` | A-033 追加 | `POST /account/passkeys/options` |
| passkey | `permissions/passkey.md` | A-034 追加, A-035 削除, A-038 追加, A-044 削除, A-068 置き場を移す | `POST /account/passkeys/verify`, `POST /account/passkeys/delete`, `POST /recover/verify`, `POST /admin/users/{account_id}/delete-passkeys`, `migrate-credentials` |
| 復旧の申し込み（recover） | `permissions/recover.md` | A-036 復旧のメールを送る | `GET /recover`, `POST /recover` |
| 復旧の challenge（recover/options） | `permissions/recover_options.md` | A-037 追加 | `POST /recover/options` |
| 招待（invites） | `permissions/invites.md` | A-039 追加 | `POST /invites` |
| 招待（invite） | `permissions/invite.md` | A-040 取得 | `GET /invite` |
| 管理者（admins） | `permissions/admins.md` | A-045 追加, A-046 削除, A-047 取得 | `POST /admin/users/{account_id}/grant-admin`, `grant-admin`, `POST /admin/users/{account_id}/revoke-admin`, `revoke-admin`, `GET /admin/whoami` |
| 管理画面の表紙（admin） | `permissions/admin.md` | A-048 取得 | `GET /admin` |
| 監査の記録（audit） | `permissions/audit.md` | A-051 一覧, A-072 追加 | `GET /admin/audit` |
| 登録の鍵（Initial Access Token） | `permissions/Initial_Access_Token.md` | A-056 一覧, A-057 追加, A-058 失効させる | `GET /admin/iats`, `GET /admin/iats/new`, `POST /admin/iats/new`, `mint`, `POST /admin/iats/{hash}/revoke` |
| 登録の鍵の生の値（iats/flash） | `permissions/iats_flash.md` | A-059 一度だけ見せる | `GET /admin/iats/flash/{flash_id}` |
| 試しの RP（デモ） | `permissions/demo-rp.md` | A-060 ログインを試す | `GET /`, `GET /callback` |
| 道の送り返し | `permissions/redirects.md` | A-061 BASE_PATH へ送る | `GET /（host の直下）`, `GET {BASE_PATH}/（host の直下）` |
| メールのリンク（r） | `permissions/r.md` | A-062 アプリか画面へ渡す | `GET /r（host の直下）` |
| アプリの関連づけ（apple-app-site-association） | `permissions/apple-app-site-association.md` | A-063 取得 | `GET /.well-known/apple-app-site-association（host の直下）` |
| FIDO の適合試験の登録（fido/attestation） | `permissions/fido_attestation.md` | A-064 試しに登録する | `POST /fido/attestation/options（host の直下・試験の時だけ）`, `POST /fido/attestation/result（host の直下・試験の時だけ）` |
| FIDO の適合試験の認証（fido/assertion） | `permissions/fido_assertion.md` | A-065 試しに認証する | `POST /fido/assertion/options（host の直下・試験の時だけ）`, `POST /fido/assertion/result（host の直下・試験の時だけ）` |
| FIDO の MDS（fido/mds） | `permissions/fido_mds.md` | A-066 試しの MDS を確かめる・置く | `POST /fido/mds/_verify（host の直下・試験の時だけ）`, `POST /fido/mds/config（host の直下・試験の時だけ）` |
| 期限の切れた記録 | `permissions/expired-records.md` | A-069 掃除する |  |
| 端末への通知（FCM） | `permissions/FCM.md` | A-070 送る |  |
| メール | `permissions/mail.md` | A-071 送る |  |
| SSO のセッション（sid）と token | `permissions/sso-sessions-and-tokens.md` | A-074 削除 | `POST /account/sign-out-everywhere`, `POST /admin/users/{account_id}/sign-out-everywhere` |

## Screen index

| surface | file |
|---|---|
| ログインと登録（利用者のブラウザ） | `screens/login-and-registration.md` |
| アカウントの画面 | `screens/account-pages.md` |
| CIBA の承認 | `screens/ciba-approval.md` |
| 管理画面 | `screens/admin-console.md` |
| メール | `screens/mail.md` |
| 試しの RP | `screens/demo-rp.md` |

## Settings index

| setting | name | file |
|---|---|---|
| ST-001 | env:ADDR | `settings/env.md` |
| ST-002 | env:APPLE_APP_ID | `settings/env.md` |
| ST-003 | env:APP_ANDROID_PACKAGE | `settings/env.md` |
| ST-004 | env:APP_NAME | `settings/env.md` |
| ST-005 | env:APP_SCHEME | `settings/env.md` |
| ST-006 | env:BASE_PATH | `settings/env.md` |
| ST-007 | env:CIBA_RP_SECRET | `settings/env.md` |
| ST-008 | env:CONFORMANCE_FAPI_CALLBACK | `settings/env.md` |
| ST-009 | env:FAPI1_KID | `settings/env.md` |
| ST-010 | env:FAPI1_X | `settings/env.md` |
| ST-011 | env:FAPI1_Y | `settings/env.md` |
| ST-012 | env:FAPI2_KID | `settings/env.md` |
| ST-013 | env:FAPI2_X | `settings/env.md` |
| ST-014 | env:FAPI2_Y | `settings/env.md` |
| ST-015 | env:FIDO_CONFORMANCE_ENABLED | `settings/env.md` |
| ST-016 | env:FIDO_ORIGIN | `settings/env.md` |
| ST-017 | env:FIDO_RP_ID | `settings/env.md` |
| ST-018 | env:FIDO_RP_NAME | `settings/env.md` |
| ST-019 | env:FIRESTORE_DATABASE_ID | `settings/env.md` |
| ST-020 | env:FIRESTORE_EMULATOR_HOST | `settings/env.md` |
| ST-021 | env:GCLOUD_PROJECT | `settings/env.md` |
| ST-022 | env:GOOGLE_CLOUD_PROJECT | `settings/env.md` |
| ST-023 | env:INTROSPECTION_CLIENT_IDS | `settings/env.md` |
| ST-024 | env:INVITE_CLIENT_IDS | `settings/env.md` |
| ST-025 | env:KMS_ES256_KEY | `settings/env.md` |
| ST-026 | env:KMS_RS256_KEY | `settings/env.md` |
| ST-027 | env:K_SERVICE | `settings/env.md` |
| ST-028 | env:LEGACY_HOSTS | `settings/env.md` |
| ST-029 | env:LOG_PSEUDONYM_KEY | `settings/env.md` |
| ST-030 | env:MAIL_FROM | `settings/env.md` |
| ST-031 | env:ORIGIN | `settings/env.md` |
| ST-032 | env:PORT | `settings/env.md` |
| ST-033 | env:RESEND_API_KEY | `settings/env.md` |
| ST-034 | env:RUST_LOG | `settings/env.md` |
| ST-035 | deploy:配備の形 | `settings/deploy.md` |
| ST-036 | env:EDGE_PROXY_SECRET | `settings/env.md` |
| ST-037 | env:PASSKEY_APPLE_APP_IDS | `settings/env.md` |
| ST-038 | env:SQLITE_PATH | `settings/env.md` |
| ST-039 | env:KMS_ES256_VERIFY_ONLY | `settings/env.md` |
| ST-040 | env:KMS_RS256_VERIFY_ONLY | `settings/env.md` |

## External system index

| id | name | file |
|---|---|---|
| X-01 | Cloud KMS（署名鍵） | `external/X-01.md` |
| X-02 | Secret Manager | `external/X-02.md` |
| X-03 | Firestore | `external/X-03.md` |
| X-04 | GCP のメタデータサーバ | `external/X-04.md` |
| X-05 | Firebase Cloud Messaging（FCM） | `external/X-05.md` |
| X-06 | Resend（メールの送り手） | `external/X-06.md` |
| X-07 | client の jwks_uri（RP の公開鍵の置き場） | `external/X-07.md` |
| X-08 | FIDO の MDS の BLOB と CRL の置き場 | `external/X-08.md` |
| X-09 | Cloud Run（実行・受け口・配備） | `external/X-09.md` |

## Data model index

| id | table | file |
|---|---|---|
| D-001 | accessTokens | `data/accessTokens.md` |
| D-002 | accountLocks | `data/accountLocks.md` |
| D-003 | accounts | `data/accounts.md` |
| D-004 | accountsByUuid | `data/accountsByUuid.md` |
| D-005 | adminIatFlash | `data/adminIatFlash.md` |
| D-006 | admins | `data/admins.md` |
| D-007 | auditLog | `data/auditLog.md` |
| D-008 | authCodes | `data/authCodes.md` |
| D-009 | cibaHistory | `data/cibaHistory.md` |
| D-010 | cibaRequests | `data/cibaRequests.md` |
| D-011 | clients | `data/clients.md` |
| D-012 | credentials | `data/credentials.md` |
| D-013 | dcrTokens | `data/dcrTokens.md` |
| D-014 | emailChallenges | `data/emailChallenges.md` |
| D-015 | fcmTokens | `data/fcmTokens.md` |
| D-016 | fidoChallenges | `data/fidoChallenges.md` |
| D-017 | fidoCredentials | `data/fidoCredentials.md` |
| D-018 | interactions | `data/interactions.md` |
| D-019 | nonces | `data/nonces.md` |
| D-020 | parRequests | `data/parRequests.md` |
| D-021 | profiles | `data/profiles.md` |
| D-022 | refreshFamilyRevocations | `data/refreshFamilyRevocations.md` |
| D-023 | refreshTokens | `data/refreshTokens.md` |
| D-024 | sessions | `data/sessions.md` |
| D-025 | webauthnChallenges | `data/webauthnChallenges.md` |
| D-026 | static_clients | `data/static_clients.md` |
| D-027 | fcmDevices | `data/fcmDevices.md` |

## Source

- repo: son-risa/rust-idp (the version is the commit that holds this folder)
- seven-lists folder: site/requirements/data
- page: https://docs.amate.ai/idp/requirements/ (each ID's "Page:" line links to its row there)
- promises: 175 active (3 retired, 178 in all)
- Details are in `source.json`.
