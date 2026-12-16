# Objects × operations × permissions: 利用者の profile（me/profile）

## A-017 利用者の profile（me/profile） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-017
- Type: 取得. Operation: (none). Original name: (none). Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 可 / RP (自分のでない物) 条件つき / 仕組み 該当しない
- When refused: 断る
- Screens: SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-021 profiles (sure)
- Promises: PRM-28 (RD-28)
- Requirement detail RD-28: An access token bound to DPoP cannot be used without a proof from the bound key (cnf.jkt check on the resource server side).
- Entry 1: API の道 `GET /me/profile`
  - 認証の種類: `access token`
  - 条件: token の本人の、編集できる claim だけ返す
  - 関係の決まり方: RP の他: token を持てば通る（Bearer は持ち手を確かめない）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1137-1149`

## A-018 利用者の profile（me/profile） × 更新
- Page: https://docs.amate.ai/idp/requirements/#op-A-018
- Type: 更新. Operation: (none). Original name: PUT me/profile・account/profile. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 入口で違う / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 入口で違う / 管理者 (自分のでない物) 口無し / RP (自分の物) 入口で違う / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）), SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-021 profiles (sure)
- Promises: PRM-81 (RD-81), PRM-82 (RD-82), PRM-161 (RD-161)
- Requirement detail RD-81: Adding, deleting and renaming passkeys is allowed only for a session recently verified with a passkey.
- Requirement detail RD-82: POSTs to the account page are accepted only from its own origin.
- Requirement detail RD-161: A name with control characters, characters that change the writing direction, or too many characters is refused, and when it is refused no field is written (the same for registration, invitations, the account page and the profile API).
- Entry 1: API の道 `PUT /me/profile`
  - Permissions: 匿名 断 / 利用者 (自分の物) 口無し / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 口無し / 管理者 (自分のでない物) 口無し / RP (自分の物) 可 / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `access token`
  - 条件: token の本人の profile を、編集できる claim だけ書き換える（送った欄だけ。検査は登録の画面と同じ）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1151-1179, src/registration.rs:1139-1165`
- Entry 2: API の道 `POST /account/profile`
  - Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 口無し / RP (自分の物) 口無し / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `cookie（sid、確かめ済み）`
  - 条件: 最近 passkey で本人と確かめたセッションで、自分の origin から来たとき。名前（name）だけを変える
  - 確かめ方: handler と試験（src/web/account.rs:898-930）を読んだ
  - 根拠: `src/web/account.rs:688-707, src/web/account.rs:97-111, src/web/mod.rs:479-489`
