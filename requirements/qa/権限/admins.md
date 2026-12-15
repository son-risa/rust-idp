# 物×処理×権限: 管理者（admins）

## A-045 管理者（admins） × 追加
- 型: 追加。処理: （無し）。元の名: grant-admin。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 断／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-018（利用者の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 約束: PRM-70（RD-70）
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 入口 1: 管理画面の道 `POST /admin/users/{account_id}/grant-admin`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。既に管理者なら何もしない
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:651-687`
- 入口 2: 運用の道具（CLI） `grant-admin`
  - 確かめ方: 運用者が打つ。最初の管理者はこの道で作る
  - 根拠: `src/gcp.rs:528`

## A-046 管理者（admins） × 削除
- 型: 削除。処理: （無し）。元の名: revoke-admin。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 断／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-018（利用者の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 約束: PRM-70（RD-70）、PRM-72（RD-72）
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 要件詳細 RD-72: 最後の管理者は外せない（並走の 2 つの revoke でも 1 つだけ通る）
- 入口 1: 管理画面の道 `POST /admin/users/{account_id}/revoke-admin`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。最後の管理者は外せない（409）。自分を外すと管理画面の外の完了の画面で終わる
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:1742-1795）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:689-748、src/web/admin.rs:736-740`
- 入口 2: 運用の道具（CLI） `revoke-admin`
  - 確かめ方: 運用者が打つ
  - 根拠: `src/gcp.rs:587`

## A-047 管理者（admins） × 取得
- 型: 取得。処理: （無し）。元の名: admin/whoami。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 断／利用者（自分のでない物） 該当しない／管理者（自分の物） 可／管理者（自分のでない物） 該当しない／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 約束: PRM-71（RD-71）
- 要件詳細 RD-71: 管理画面は管理者だけが開ける（未ログインはサインインへ、管理者でなければ 403）
- 入口 1: 管理画面の道 `GET /admin/whoami`
  - 認証の種類: `管理者`
  - 条件: 管理者なら自分の account_id を返す。未ログインは 401（サインインへ送らない）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:89-100、src/web/admin.rs:22-59`
