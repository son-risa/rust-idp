# Objects × operations × permissions: ログインの challenge（login/passkey/options）

## A-007 ログインの challenge（login/passkey/options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-007
- Type: 追加. Operation: (none). Original name: (none). Via: 親
- Permissions: 匿名 可 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- Screens: SC-001 (passkey でサインインする画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-025 webauthnChallenges (sure)
- Promises: PRM-61 (RD-61), PRM-122 (RD-122)
- Requirement detail RD-61: The passkey options for login do not reveal whether someone is registered (the body is not read, and allowCredentials is always empty).
- Requirement detail RD-122: Even when instances are replaced (an instance stops in the middle of a login and a new one starts), the in-progress login state, sessions, authorization codes and access tokens remain in the store, and the new instance can continue.
- Entry 1: API の道 `POST /login/{uid}/passkey/options`
  - 認証の種類: `無し`
  - 条件: 誰でも challenge を作れる。本文は読まず、いつも allowCredentials を空で返す（登録の有無で応答が変わらない）。利用者は verify で assertion の userHandle から引く
  - 確かめ方: handler と試験（src/web/flow_tests.rs:442）を読んだ
  - 根拠: `src/web/login.rs:186-220`
