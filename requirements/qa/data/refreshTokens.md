# Data model: D-023 refreshTokens
- Page: https://docs.amate.ai/idp/requirements/#dm-D-023

- Kind: コレクション. Columns: 11. Primary key: token
- Unit notes: authTime(秒)
- Relation: ~> accounts ((accountId) to (accountId)). Store::revoke_account と、refresh で accounts を accountId で引いて凍結を見る所（呼ぶ所と、呼び先の ensure_account_active） (`src/firestore_store.rs:549, 551; src/grants.rs:449, 547, 181-194`)
- Relation: ~> clients|static_clients (clientId). refresh した client と突き合わせる (`src/grants.rs:389`)
- Relation: ~> refreshFamilyRevocations (familyId). 系列の札を引く (`src/grants.rs:420; src/firestore_store.rs:461`)
- Relation: ~> refreshTokens (replacedBy). 失効のとき replacedBy を辿る (`src/firestore_store.rs:98`)
- Unlinked column: jkt: DPoP 鍵の拇印。指す表が無い
- Shape: `refreshTokens: [{token:string @pk, clientId:string, accountId:string, scope:string, expiresAt:timestamp, resource:string?, jkt:string?, acr:string?, authTime:datetime(秒)?, familyId:string, used:bool, replacedBy:string?}]`
- Operations that read or write it (sure): A-009 (token（access・refresh・ID） / 発行する), A-013 (token（access・refresh） / 失効させる), A-035 (passkey / 削除), A-038 (passkey / 追加), A-041 (アカウント / 止める), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-074 (SSO のセッション（sid）と token / 削除)
- Promises: none
