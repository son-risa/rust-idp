# Objects × operations × permissions: client

## A-012 client × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-012
- Type: 追加. Operation: (none). Original name: oauth/register（DCR）. Via: 全体
- Permissions: 匿名 条件つき / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure), D-013 dcrTokens (sure)
- Promises: PRM-4 (RD-4), PRM-13 (RD-13), PRM-54 (RD-54), PRM-55 (RD-55), PRM-56 (RD-56), PRM-58 (RD-58), PRM-89 (RD-89), PRM-98 (RD-98), PRM-107 (RD-107), PRM-118 (RD-118), PRM-126 (RD-126), PRM-153 (RD-153), PRM-159 (RD-159)
- Requirement detail RD-4: A one-time Initial Access Token is consumed when it creates one client and does not allow a second registration (only a reusable IAT is the exception).
- Requirement detail RD-13: IATs and client_secrets are not stored as raw values, only as hashes (the raw value is returned once in the response).
- Requirement detail RD-54: DCR registers a redirect_uri only when it is https, its host is allowed by the IAT, and it has no fragment and no userinfo.
- Requirement detail RD-55: DCR registers only grants allowed by the IAT, and does not create a private_key_jwt client without a key source (jwks or jwks_uri).
- Requirement detail RD-56: post_logout_redirect_uri and initiate_login_uri are bound by the same host rule as redirect_uri.
- Requirement detail RD-58: Fetching a jwks_uri uses https only, refuses internal addresses after name resolution, and does not follow redirects (SSRF).
- Requirement detail RD-89: Registration with a one-time IAT is allowed only within the per-IP rate limit.
- Requirement detail RD-98: DocumentStore::delete_doc_if_unchanged deletes only when the version read is the current version.
- Requirement detail RD-107: Uniqueness: a credential id belongs to exactly one account, and a client_id or IAT hash that collides is not registered.
- Requirement detail RD-118: The rate limits (signup and recovery emails: 30 per hour per IP and 5 per hour per address; DCR: 5 per hour per IP; CIBA requests: 3 per 60 seconds per client and login_hint) are a single limit across all instances that share the same store. Concurrent requests do not get past the limit.
- Requirement detail RD-126: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- Requirement detail RD-153: A client registered through DCR as a private_key_jwt client (ConfidentialKey) is required to use PKCE, PAR and DPoP, and no client_secret is issued to it.
- Requirement detail RD-159: Rate limit records do not hold email addresses or IP addresses as they are.
- Entry 1: API の道 `POST /oauth/register`
  - 認証の種類: `Initial Access Token（Bearer、一度きり）`
  - 条件: 管理者が発行した IAT を持つこと。期限内で、使い捨ての IAT は 1 度で消える。IAT の制約（profile・redirect の host など）の内の client だけ作れる。使い捨ての IAT は IP ごとの回数の上限が掛かる
  - 関係の決まり方: 呼ぶ時点では client が無いので、誰の列は匿名（IAT を持つ人）とした
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1208-1359, src/web/oidc.rs:1274, src/web/oidc.rs:1309, src/web/oidc.rs:1318-1335`

## A-052 client × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-052
- Type: 一覧. Operation: (none). Original name: admin/clients. Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-019 (client の一覧)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure)
- Promises: PRM-71 (RD-71)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/clients`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:787-819`

## A-053 client × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-053
- Type: 取得. Operation: (none). Original name: admin/clients/{client_id}. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-020 (client の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure)
- Promises: PRM-71 (RD-71)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/clients/{client_id}`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:821-928`

## A-054 client × 失効させる
- Page: https://docs.amate.ai/idp/requirements/#op-A-054
- Type: 動作. Operation: 失効させる. Original name: admin/clients/revoke. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-020 (client の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure)
- Promises: PRM-24 (RD-24), PRM-70 (RD-70)
- Requirement detail RD-24: When an administrator revokes a client, the client's registration is removed.
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Entry 1: 管理画面の道 `POST /admin/clients/{client_id}/revoke`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1104-1124`
- Entry 2: 運用の道具（CLI） `revoke-client`
  - 確かめ方: 運用者が打つ
  - 根拠: `src/gcp.rs:415`

## A-055 client × 更新
- Page: https://docs.amate.ai/idp/requirements/#op-A-055
- Type: 更新. Operation: (none). Original name: post-logout・initiate-login. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-020 (client の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure)
- Promises: PRM-56 (RD-56), PRM-70 (RD-70), PRM-97 (RD-97)
- Requirement detail RD-56: post_logout_redirect_uri and initiate_login_uri are bound by the same host rule as redirect_uri.
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Requirement detail RD-97: DocumentStore::set_doc_if_unchanged writes only when the version read is the current version (with an old version it loses and returns false).
- Entry 1: 管理画面の道 `POST /admin/clients/{client_id}/post-logout`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。post_logout_redirect_uris を置き換える
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:946-1027`
- Entry 2: 管理画面の道 `POST /admin/clients/{client_id}/initiate-login`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。initiate_login_uri を置き換える
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1037-1102`

## A-067 client × 静的な client を移す
- Page: https://docs.amate.ai/idp/requirements/#op-A-067
- Type: 動作. Operation: 静的な client を移す. Original name: migrate-static-clients. Via: 全体
- Permissions: no row (権限の列の誰にも道が無い。)
- External systems: X-02 (Secret Manager), X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure)
- Note: 運用者が運用の道具（CLI）で打つだけ。権限の列は運用者を持たない
- Promises: none
- Entry 1: 運用の道具（CLI） `migrate-static-clients`
  - 確かめ方: 運用者が打つ。コードに在る静的な client を Firestore の clients へ写す
  - 根拠: `src/gcp.rs:768`
