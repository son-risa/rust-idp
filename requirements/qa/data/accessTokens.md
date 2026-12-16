# Data model: D-001 accessTokens
- Page: https://docs.amate.ai/idp/requirements/#dm-D-001

- Kind: コレクション. Columns: 10. Primary key: token
- Unit notes: authTime(秒)
- Relation: ~> accounts ((accountId) to (accountId)). Store::revoke_account。凍結・削除・passkey の削除・復旧で、accounts の accountId を鍵に accessTokens を引いて消す (`src/firestore_store.rs:548, 551`)
- Relation: ~> clients|static_clients (clientId). revoke で認証した client と clientId を突き合わせる (`src/web/oidc.rs:740`)
- Unlinked column: jkt: DPoP 鍵の拇印。指す表が無い
- Unlinked column: aud: resource の URI。id でない
- Shape: `accessTokens: [{token:string @pk, clientId:string, accountId:string, scope:string, expiresAt:timestamp, jkt:string?, aud:string?, acr:string?, authTime:datetime(秒)?, authorizationDetails:string(JSON)?, mandateConsumed:bool?}]`
- Operations that read or write it (sure): A-009 (token（access・refresh・ID） / 発行する), A-010 (token（access・refresh） / 取得), A-011 (支払いの委任（mandate） / 使い切る), A-013 (token（access・refresh） / 失効させる), A-035 (passkey / 削除), A-038 (passkey / 置換), A-041 (アカウント / 止める), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-074 (SSO のセッション（sid）と token / 削除)
- Promises: none
