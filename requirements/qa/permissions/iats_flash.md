# Objects × operations × permissions: 登録の鍵の生の値（iats/flash）

## A-059 登録の鍵の生の値（iats/flash） × 一度だけ見せる
- Page: https://docs.amate.ai/idp/requirements/#op-A-059
- Type: 動作. Operation: 一度だけ見せる. Original name: admin/iats/flash. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 見えない
- Screens: SC-023 (発行した IAT を一度だけ見せる画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-005 adminIatFlash (sure)
- Promises: PRM-12 (RD-12)
- Requirement detail RD-12: The raw value of an IAT is shown only once, to the administrator who issued it (not to other administrators, and to only one even when concurrent).
- Entry 1: 管理画面の道 `GET /admin/iats/flash/{flash_id}`
  - 認証の種類: `管理者`
  - 条件: 管理者のうち、その IAT を発行した人（文書の minted_by）だけが見られる。1 度見せたら消す。ほかの管理者には「表示済み」と同じ画面を返し、文書は消さない。GET なので門は掛からない
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）。自: 文書の minted_by が自分の accountId
  - 確かめ方: handler と試験（src/web/admin.rs:1901、src/web/flow_tests.rs:866）を読んだ
  - 根拠: `src/web/admin.rs:1410-1490, src/web/admin.rs:1435-1449`
