# Data model: D-018 interactions
- Page: https://docs.amate.ai/idp/requirements/#dm-D-018

- Kind: コレクション. Columns: 6. Primary key: uid
- Unit notes: authTime(秒)
- Relation: ~> accounts ((accountId) to (accountId)). accounts から引いたアカウントの accountId を書く (`src/web/login.rs:236, 169`)
- Relation: ~> parRequests (requestUri). urn の接頭辞を外した値が parRequests の id (`src/web/oidc.rs:327, 441; src/par.rs:84-88`)
- Unlinked column: browserBinding: cookie の秘密の hash。指す表が無い
- Shape: `interactions: [{uid:string @pk, rawQuery:string, browserBinding:string, expiresAt:timestamp, accountId:string?, authTime:datetime(秒)?, requestUri:string?}]`
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-004 (認可の要求（authorize） / 再開する), A-005 (認可の要求（authorize） / 取得), A-006 (認可の要求（authorize） / 取り消す), A-008 (SSO のセッション（sid） / ログインして code を出す), A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-029 (アカウント / 追加), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-038 (passkey / 追加)
- Promises: none
