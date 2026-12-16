# Objects × operations × permissions: 登録の challenge（signup/passkey/options）

## A-028 登録の challenge（signup/passkey/options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-028
- Type: 追加. Operation: (none). Original name: (none). Via: 親
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-005 (登録の passkey を作る画面), SC-006 (招待の passkey を作る画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-012 credentials (sure), D-014 emailChallenges (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-14 (RD-14)
- Requirement detail RD-14: An email token or invitation left over after registration can no longer create a passkey.
- Entry 1: API の道 `POST /signup/passkey/options`
  - 認証の種類: `メールの token`
  - 条件: 生きた token を持ち、そのアドレスがまだ登録されていないとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:760-826, src/web/register.rs:733-753`
