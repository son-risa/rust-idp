# Data model: D-008 authCodes
- Page: https://docs.amate.ai/idp/requirements/#dm-D-008

- Kind: コレクション. Columns: 15. Primary key: code
- Unit notes: authTime(秒)
- Relation: ~> accounts ((accountId) to (accountId)). token で accounts を accountId で引き、凍結を見る（呼ぶ所と、呼び先の ensure_account_active） (`src/grants.rs:311, 347, 181-194`)
- Relation: ~> clients|static_clients (clientId). token で認証した client と突き合わせる (`src/grants.rs:226`)
- Relation: ~> accessTokens (issuedAccessToken). 再利用のとき、この id で accessTokens を消す (`src/firestore_store.rs:286-287`)
- Relation: ~> refreshTokens (issuedRefreshToken). 再利用のとき、この id から refreshTokens の系列を消す (`src/firestore_store.rs:291-292`)
- Unlinked column: dpopJkt: DPoP 鍵の拇印。指す表が無い
- Unlinked column: nonce: RP が付けた値。id でない
- Shape: `authCodes: [{code:string @pk, clientId:string, accountId:string, redirectUri:string, scope:string, authTime:datetime(秒), expiresAt:timestamp, used:bool, nonce:string?, codeChallenge:string?, codeChallengeMethod:string?, acr:string?, dpopJkt:string?, resource:string?, issuedAccessToken:string?, issuedRefreshToken:string?}]`
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-004 (認可の要求（authorize） / 再開する), A-009 (token（access・refresh・ID） / 発行する)
- Promises: none
