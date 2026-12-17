# Objects × operations × permissions: 管理画面の表紙（admin）

## A-048 管理画面の表紙（admin） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-048
- Type: 取得. Operation: (none). Original name: (none). Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-016 (管理画面の表紙)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-71 (RD-71), PRM-141 (RD-141)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Requirement detail RD-141: When someone who is not signed in opens the admin console, they are sent to the sign-in page at the entry. Once they sign in there, they are returned to the admin console; if the sign-in ends in an error, they are not returned.
- Entry 1: 管理画面の道 `GET /admin`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:206-221`
