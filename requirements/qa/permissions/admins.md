# Objects × operations × permissions: 管理者（admins）

## A-045 管理者（admins） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-045
- Type: 追加. Operation: (none). Original name: grant-admin. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 断 / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-018 (利用者の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-70 (RD-70)
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Entry 1: 管理画面の道 `POST /admin/users/{account_id}/grant-admin`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。既に管理者なら何もしない
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:651-687`
- Entry 2: 運用の道具（CLI） `grant-admin`
  - 確かめ方: 運用者が打つ。最初の管理者はこの道で作る
  - 根拠: `src/gcp.rs:528`

## A-046 管理者（admins） × 削除
- Page: https://docs.amate.ai/idp/requirements/#op-A-046
- Type: 削除. Operation: (none). Original name: revoke-admin. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 断 / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-018 (利用者の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-70 (RD-70), PRM-72 (RD-72)
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Requirement detail RD-72: The last administrator cannot be removed (even with two concurrent revocations, only one succeeds).
- Entry 1: 管理画面の道 `POST /admin/users/{account_id}/revoke-admin`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。最後の管理者は外せない（409）。自分を外すと管理画面の外の完了の画面で終わる
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:1742-1795）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:689-748, src/web/admin.rs:736-740`
- Entry 2: 運用の道具（CLI） `revoke-admin`
  - 確かめ方: 運用者が打つ
  - 根拠: `src/gcp.rs:587`

## A-047 管理者（admins） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-047
- Type: 取得. Operation: (none). Original name: admin/whoami. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 断 / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 該当しない / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-71 (RD-71)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/whoami`
  - 認証の種類: `管理者`
  - 条件: 管理者なら自分の account_id を返す。未ログインは 401（サインインへ送らない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:89-100, src/web/admin.rs:22-59`
