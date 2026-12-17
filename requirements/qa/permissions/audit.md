# Objects × operations × permissions: 監査の記録（audit）

## A-051 監査の記録（audit） × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-051
- Type: 一覧. Operation: (none). Original name: admin/audit. Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-024 (監査の記録)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-71 (RD-71)
- Requirement detail RD-71: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- Entry 1: 管理画面の道 `GET /admin/audit`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:750-783`

## A-072 監査の記録（audit） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-072
- Type: 追加. Operation: (none). Original name: audit_log::begin. Via: 親
- Status: 内部のきっかけで動く
- Permissions: no row (人や client の入口が無く、内部のきっかけで動く（権限の行を持たない）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Note: 管理画面と CLI で状態を変える操作と、利用者の passkey の追加・削除の中で、変更の前に書く。書けなければその操作を断る
- Promises: PRM-142 (RD-142)
- Requirement detail RD-142: Every operation in the admin console or the CLI that changes state (disabling, re-enabling or deleting an account, removing passkeys, granting or revoking administrator rights, revoking a client or an IAT, and so on), and every passkey a user adds or removes, leaves one record in the audit log of who did what to which item. If the record cannot be written, the operation is refused.
