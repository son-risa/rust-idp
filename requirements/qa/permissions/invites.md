# Objects × operations × permissions: 招待（invites）

## A-039 招待（invites） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-039
- Type: 追加. Operation: (none). Original name: (none). Via: 全体
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-003 accounts (sure), D-012 credentials (sure), D-014 emailChallenges (sure)
- Promises: PRM-57 (RD-57), PRM-76 (RD-76), PRM-170 (RD-170)
- Requirement detail RD-57: The return_to of an invitation must be under an origin registered by that client.
- Requirement detail RD-76: Only confidential clients listed in INVITE_CLIENT_IDS can request invitations and account suspension.
- Requirement detail RD-170: If the address to invite is already registered, no invitation link is issued.
- Entry 1: API の道 `POST /invites`
  - 認証の種類: `client 認証（INVITE_CLIENT_IDS の client）`
  - 条件: confidential で INVITE_CLIENT_IDS に載った client だけ。止まったアカウント宛てには status=disabled を返す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:527-589, src/web/register.rs:592-610`
  - Settings that apply: ST-024 (env:INVITE_CLIENT_IDS)
