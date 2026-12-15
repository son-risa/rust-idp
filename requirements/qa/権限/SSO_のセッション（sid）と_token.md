# 物×処理×権限: SSO のセッション（sid）と token

## A-074 SSO のセッション（sid）と token × 削除
- 型: 削除。処理: （無し）。元の名: account/sign-out-everywhere・admin/users/sign-out-everywhere（全部の端末からログアウト）。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 入口で違う／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 入口で違う／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-011（アカウントの画面（passkey と名前））、SC-018（利用者の詳しい画面）
- 記録する表: D-001 accessTokens（確か）、D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-023 refreshTokens（確か）、D-024 sessions（確か）
- 約束: PRM-147（RD-147）、PRM-173（RD-173）
- 要件詳細 RD-147: 全部の端末からのログアウトは、その人の session（押した端末のものも）・access token・refresh token を全部消し、アカウントは凍結しない。ほかの人の session・token には触れない。本人はアカウントの画面から、管理者は利用者の画面から行え、どちらも監査の記録を残す。探せない・消せないものがあれば成功と返さない。本人の画面では押した端末の session を最後に消し、失敗したら cookie を残すので、もう一度押せば消し直せる。消す前にログアウトの時刻をアカウントに残し、その時刻以前のサインインから出たコード・refresh token と、その時刻以前に作られた CIBA の要求からは、消している間に回された refresh token も含めて、token を出さない。その時刻以前にサインインした session は、/authorize・アカウントの画面・管理画面・CIBA の承認の画面ではログインしていない扱いにする（全部の端末からのログアウトの押し直しだけは通す）。その時刻以前に作られた Pending の CIBA の要求は、その人の要求の一覧を出すときと、同じ client が同じ人へ要求し直したときに、拒否として閉じる。一覧には出さず、client の poll には access_denied を返し、要求し直せば新しい要求になる
- 要件詳細 RD-173: CIBA の承認の challenge は出した時刻を持つ。全部の端末からのログアウトの時刻以前に出した challenge では、passkey の署名が正しくても承認できない。出した時刻の無い challenge も同じく扱う。その時刻より後に出した challenge では承認できる
- 入口 1: API の道 `POST /account/sign-out-everywhere`
  - 権限: 匿名 断／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
  - 断るときの見え方: 断る
  - 認証の種類: `cookie（sid）`
  - 条件: ログインしている本人の session（押した端末のものも）・access token・refresh token を全部消す。凍結はしない。自分の origin から来た POST だけ（admin_same_origin）。消しきれなければ成功と返さず、押した端末の session と cookie は残す。消す前にログアウトの時刻（signedOutBefore）を残し、その時刻以前のサインインから出たコード・refresh token と、その時刻以前に作られた CIBA の要求からは発行しない（src/grants.rs の ensure_account_active）。その時刻以前にサインインした session は、/authorize・/account・管理画面・CIBA の承認の画面ではログインしていない扱い（押し直しのこの道だけは通す）
  - 関係の決まり方: 自: session の本人。ほかの人の session・token には触れない
  - 確かめ方: handler と試験（src/web/account.rs:982-1132）を読んだ
  - 根拠: `src/web/account.rs:629-677、src/account_admin.rs:297-349、src/web/mod.rs:480-489`
- 入口 2: 管理画面の道 `POST /admin/users/{account_id}/sign-out-everywhere`
  - 権限: 匿名 断／利用者（自分の物） 口無し／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
  - 断るときの見え方: 断る
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。その人の session・access token・refresh token を全部消す。凍結はしない。自分にも使える。消す前にログアウトの時刻（signedOutBefore）を残し、その時刻以前のサインインからは発行しない
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:2023）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:423-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:507-530`
