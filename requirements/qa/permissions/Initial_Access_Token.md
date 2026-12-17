# Objects × operations × permissions: 登録の鍵（Initial Access Token）

## A-056 登録の鍵（Initial Access Token） × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-056
- Type: 一覧. Operation: (none). Original name: admin/iats. Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-021 (IAT の一覧)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-013 dcrTokens (sure)
- Promises: PRM-71 (RD-71)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/iats`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1128-1177`

## A-057 登録の鍵（Initial Access Token） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-057
- Type: 追加. Operation: (none). Original name: admin/iats/new. Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-022 (IAT を発行する画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-005 adminIatFlash (sure), D-013 dcrTokens (sure)
- Promises: PRM-12 (RD-12), PRM-13 (RD-13), PRM-70 (RD-70), PRM-71 (RD-71)
- Requirement detail RD-12: The raw value of an IAT is shown only once, to the administrator who issued it (not to other administrators, and to only one even when concurrent).
- Requirement detail RD-13: IATs and client_secrets are not stored as raw values, only as hashes (the raw value is returned once in the response).
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/iats/new`
  - 認証の種類: `管理者`
  - 条件: 発行の画面を出す
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1232-1264`
- Entry 2: 管理画面の道 `POST /admin/iats/new`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。dcrTokens には hash だけを保存する。生の IAT は一度だけ見せる文書（adminIatFlash、5 分で切れる）に置き、その頁（flash）へ送る
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1275-1407, src/web/admin.rs:1381-1391`
- Entry 3: 運用の道具（CLI） `mint`
  - 確かめ方: 運用者が打つ。profile・TTL・使い回しを引数で決める
  - 根拠: `src/gcp.rs:235`

## A-058 登録の鍵（Initial Access Token） × 失効させる
- Page: https://docs.amate.ai/idp/requirements/#op-A-058
- Type: 動作. Operation: 失効させる. Original name: admin/iats/revoke. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-021 (IAT の一覧)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-013 dcrTokens (sure)
- Promises: PRM-70 (RD-70), PRM-98 (RD-98)
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Requirement detail RD-98: DocumentStore::delete_doc_if_unchanged deletes only when the version read is the current version.
- Entry 1: 管理画面の道 `POST /admin/iats/{hash}/revoke`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:1208-1230`
