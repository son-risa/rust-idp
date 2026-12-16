# Data model: D-014 emailChallenges
- Page: https://docs.amate.ai/idp/requirements/#dm-D-014

- Kind: コレクション. Columns: 6. Primary key: token
- Relation: ~> accounts (email). 覗いた email で accounts を引く (`src/web/register.rs:212-213; src/registration.rs:498, 445`)
- Relation: ~> interactions (uid). uid で interactions を引いてログインを済ませる (`src/registration.rs:94; src/web/mod.rs:186`)
- Unlinked column: clientId: /account の URL に写すだけで、clients を引くのは次の要求
- Unlinked column: returnTo: 戻り先の URL。id でない
- Shape: `emailChallenges: [{token:string @pk, email:string, expiresAt:timestamp, purpose:"recovery"?, returnTo:string?, uid:string?, clientId:string?}]`
- Operations that read or write it (sure): A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-027 (登録の申し込み（signup） / 取得), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-037 (復旧の challenge（recover/options） / 追加), A-038 (passkey / 置換), A-039 (招待（invites） / 追加), A-040 (招待（invite） / 取得)
- Promises: none
