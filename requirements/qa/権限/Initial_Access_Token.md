# 物×処理×権限: 登録の鍵（Initial Access Token）

## A-056 登録の鍵（Initial Access Token） × 一覧
- 型: 一覧。処理: （無し）。元の名: admin/iats。経由: 全体
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-021（IAT の一覧）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-013 dcrTokens（確か）
- 約束: PRM-71（RD-71）
- 要件詳細 RD-71: 管理画面は管理者だけが開ける（未ログインはサインインへ、管理者でなければ 403）
- 入口 1: 管理画面の道 `GET /admin/iats`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1128-1177`

## A-057 登録の鍵（Initial Access Token） × 追加
- 型: 追加。処理: （無し）。元の名: admin/iats/new。経由: 全体
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-022（IAT を発行する画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-005 adminIatFlash（確か）、D-013 dcrTokens（確か）
- 約束: PRM-12（RD-12）、PRM-13（RD-13）、PRM-70（RD-70）、PRM-71（RD-71）
- 要件詳細 RD-12: IAT の生の値は、発行した管理者に 1 度だけ見せる（ほかの管理者には見せず、並走でも 1 人だけ）
- 要件詳細 RD-13: IAT と client_secret は生の値を保存せず、ハッシュだけを持つ（生の値は応答で 1 度だけ返す）
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 要件詳細 RD-71: 管理画面は管理者だけが開ける（未ログインはサインインへ、管理者でなければ 403）
- 入口 1: 管理画面の道 `GET /admin/iats/new`
  - 認証の種類: `管理者`
  - 条件: 発行の画面を出す
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1232-1264`
- 入口 2: 管理画面の道 `POST /admin/iats/new`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。dcrTokens には hash だけを保存する。生の IAT は一度だけ見せる文書（adminIatFlash、5 分で切れる）に置き、その頁（flash）へ送る
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1275-1407、src/web/admin.rs:1381-1391`
- 入口 3: 運用の道具（CLI） `mint`
  - 確かめ方: 運用者が打つ。profile・TTL・使い回しを引数で決める
  - 根拠: `src/gcp.rs:235`

## A-058 登録の鍵（Initial Access Token） × 失効させる
- 型: 動作。処理: 失効させる。元の名: admin/iats/revoke。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-021（IAT の一覧）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-013 dcrTokens（確か）
- 約束: PRM-70（RD-70）、PRM-98（RD-98）
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 要件詳細 RD-98: DocumentStore::delete_doc_if_unchanged は、読んだ版が今の版と同じときだけ消す
- 入口 1: 管理画面の道 `POST /admin/iats/{hash}/revoke`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1208-1230`
