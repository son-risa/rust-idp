# Objects × operations × permissions: メールのリンク（r）

## A-062 メールのリンク（r） × アプリか画面へ渡す
- Page: https://docs.amate.ai/idp/requirements/#op-A-062
- Type: 動作. Operation: アプリか画面へ渡す. Original name: (none). Via: 直接
- Permissions: 匿名 可 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Promises: PRM-124 (RD-124)
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Entry 1: 送り返しの道 `GET /r（host の直下）`
  - 認証の種類: `無し（token は先の画面へ渡すだけ）`
  - 条件: メールのリンクの着地。アプリが横取りしなければ画面へ送る
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:391-398`
