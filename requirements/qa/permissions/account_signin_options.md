# Objects × operations × permissions: サインインの challenge（account/signin/options）

## A-031 サインインの challenge（account/signin/options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-031
- Type: 追加. Operation: (none). Original name: (none). Via: 全体
- Permissions: 匿名 可 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- Screens: SC-007 (復旧の passkey を作る画面), SC-011 (アカウントの画面（passkey と名前）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-124 (RD-124)
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Entry 1: API の道 `POST /account/signin/options`
  - 認証の種類: `無し（cookie（sid）があれば passkey を絞る）`
  - 条件: 誰でも challenge を作れる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:330-372`
