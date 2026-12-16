# Objects × operations × permissions: 復旧の challenge（recover/options）

## A-037 復旧の challenge（recover/options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-037
- Type: 追加. Operation: (none). Original name: (none). Via: 親
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-007 (復旧の passkey を作る画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-012 credentials (sure), D-014 emailChallenges (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-40 (RD-40), PRM-78 (RD-78)
- Requirement detail RD-40: Tokens and challenges for registration, recovery and the account page cannot be used in place of one another.
- Requirement detail RD-78: Recovery is not offered to administrators or disabled accounts.
- Entry 1: API の道 `POST /recover/options`
  - 認証の種類: `メールの token`
  - 条件: 復旧の token が生き、アカウントが止まっておらず passkey を持ち、管理者でないとき（管理者は復旧できない）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:296-343, src/web/recover.rs:31-55`
