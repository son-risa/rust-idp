# Objects × operations × permissions: アカウント（account）

## A-030 アカウント（account） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-030
- Type: 取得. Operation: (none). Original name: アカウントの画面. Via: 尋ねた人
- Permissions: 匿名 条件つき / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-011 clients (sure), D-012 credentials (sure), D-021 profiles (sure), D-026 static_clients (likely)
- Promises: PRM-124 (RD-124), PRM-163 (RD-163)
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Requirement detail RD-163: Values written by users (such as names) are shown on pages in a form that cannot act as HTML or script.
- Entry 1: 画面の道 `GET /account`
  - 認証の種類: `cookie（sid）`
  - 条件: セッションが無いか、アカウントが止まっていれば、サインインのボタンだけ出す。あれば自分の passkey の一覧と名前を出す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:127-326, src/web/account.rs:41-52`
