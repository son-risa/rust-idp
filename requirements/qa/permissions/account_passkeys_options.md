# Objects × operations × permissions: passkey を足す challenge（account/passkeys/options）

## A-033 passkey を足す challenge（account/passkeys/options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-033
- Type: 追加. Operation: (none). Original name: (none). Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-40 (RD-40), PRM-81 (RD-81), PRM-83 (RD-83)
- Requirement detail RD-40: Tokens and challenges for registration, recovery and the account page cannot be used in place of one another.
- Requirement detail RD-81: Adding, deleting and renaming passkeys is allowed only for a session recently verified with a passkey.
- Requirement detail RD-83: A person can have at most 10 passkeys.
- Entry 1: API の道 `POST /account/passkeys/options`
  - 認証の種類: `cookie（sid、確かめ済み）`
  - 条件: 最近 passkey で確かめたセッションで、passkey が上限の数より少ないとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:401-435, src/web/account.rs:97-111`
