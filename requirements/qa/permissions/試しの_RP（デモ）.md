# Objects × operations × permissions: 試しの RP（デモ）

## A-060 試しの RP（デモ） × ログインを試す
- Page: https://docs.amate.ai/idp/requirements/#op-A-060
- Type: 動作. Operation: ログインを試す. Original name: /・callback. Via: 全体
- Permissions: 匿名 可 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- Screens: SC-038 (試しの RP の入口), SC-039 (試しの RP の profile の画面)
- Promises: PRM-141 (RD-141), PRM-174 (RD-174)
- Requirement detail RD-141: When someone who is not signed in opens the admin console, they are sent to the sign-in page at the entry. Once they sign in there, they are returned to the admin console; if the sign-in ends in an error, they are not returned.
- Requirement detail RD-174: When the CIBA approval page has no session, when asking for the approval challenge returns 401, or when the approval returns 401 with the body sign-in required, it shows a message asking to sign in again with a link that carries the mark ?next=ciba. After signing in, the user is returned to the approval page. Only the marks admin and ciba are accepted, and no URL is carried.
- Entry 1: 画面の道 `GET /`
  - 認証の種類: `無し`
  - 条件: 試しの RP（public client）の画面。管理画面とアカウントの画面のサインインの入口も兼ねる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/pages.rs:10-61, src/web/admin.rs:64-70`
- Entry 2: 画面の道 `GET /callback`
  - 認証の種類: `無し`
  - 条件: code を受けて profile を出す画面（中の JS が /token と /me/profile を呼ぶ）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/pages.rs:76-277`
