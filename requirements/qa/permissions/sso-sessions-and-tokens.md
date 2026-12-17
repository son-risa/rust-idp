# Objects × operations × permissions: SSO のセッション（sid）と token

## A-074 SSO のセッション（sid）と token × 削除
- Page: https://docs.amate.ai/idp/requirements/#op-A-074
- Type: 削除. Operation: (none). Original name: account/sign-out-everywhere・admin/users/sign-out-everywhere（全部の端末からログアウト）. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 入口で違う / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 入口で違う / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）), SC-018 (利用者の詳しい画面)
- Tables written: D-001 accessTokens (sure), D-003 accounts (sure), D-004 accountsByUuid (sure), D-023 refreshTokens (sure), D-024 sessions (sure)
- Promises: PRM-147 (RD-147), PRM-173 (RD-173)
- Requirement detail RD-147: Signing out of all devices removes every session (including the one on the device used), access token and refresh token of that person, and does not disable the account. Other people's sessions and tokens are left as they are. The person can do it from the account page and an admin from the user page; both leave an audit record. If any of them cannot be looked up or removed, success is not reported. On the account page the session on the device used is removed last and its cookie is kept on failure, so pressing again retries. The time of the sign-out is recorded on the account before anything is removed, and no token is issued from a code or refresh token that comes from a sign-in at or before that time, or from a CIBA request created at or before that time, including a refresh token rotated while the removal was running. A session from a sign-in at or before that time is treated as signed out by /authorize, the account page, the admin console and the CIBA approval page (only pressing sign-out-everywhere again still works with it). A pending CIBA request created at or before that time is closed as denied when the person's pending requests are listed or when the same client asks again for the same person: it is not listed, the client's poll gets access_denied, and asking again makes a new request.
- Requirement detail RD-173: A CIBA approval challenge records when it was issued. A challenge issued at or before the time of signing out of all devices cannot approve the request, even with a valid passkey signature; a challenge with no issue time is treated the same way. A challenge issued after that time can approve.
- Entry 1: API の道 `POST /account/sign-out-everywhere`
  - Permissions: 匿名 断 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `cookie（sid）`
  - 条件: ログインしている本人の session（押した端末のものも）・access token・refresh token を全部消す。凍結はしない。自分の origin から来た POST だけ（admin_same_origin）。消しきれなければ成功と返さず、押した端末の session と cookie は残す。消す前にログアウトの時刻（signedOutBefore）を残し、その時刻以前のサインインから出たコード・refresh token と、その時刻以前に作られた CIBA の要求からは発行しない（src/grants.rs の ensure_account_active）。その時刻以前にサインインした session は、/authorize・/account・管理画面・CIBA の承認の画面ではログインしていない扱い（押し直しのこの道だけは通す）
  - 関係の決まり方: 自: session の本人。ほかの人の session・token には触れない
  - 確かめ方: handler と試験（src/web/account.rs:982-1132）を読んだ
  - 根拠: `src/web/account.rs:629-677, src/account_admin.rs:297-349, src/web/mod.rs:480-489`
- Entry 2: 管理画面の道 `POST /admin/users/{account_id}/sign-out-everywhere`
  - Permissions: 匿名 断 / 利用者 (自分の物) 口無し / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。その人の session・access token・refresh token を全部消す。凍結はしない。自分にも使える。消す前にログアウトの時刻（signedOutBefore）を残し、その時刻以前のサインインからは発行しない
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:2023）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:423-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:507-530`
