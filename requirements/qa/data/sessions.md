# Data model: D-024 sessions
- Page: https://docs.amate.ai/idp/requirements/#dm-D-024

- Kind: コレクション. Columns: 3. Primary key: sid
- Unit notes: authTime(秒)
- Relation: ~> accounts ((accountId) to (accountId)). Store::revoke_account。accounts の accountId で引いて消す (`src/firestore_store.rs:547, 551`)
- Shape: `sessions: [{sid:string @pk, accountId:string, authTime:datetime(秒), expiresAt:timestamp}]`
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-008 (SSO のセッション（sid） / ログインして code を出す), A-014 (SSO のセッション（sid） / 削除), A-027 (登録の申し込み（signup） / 取得), A-029 (アカウント / 追加), A-032 (SSO のセッション（sid） / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-038 (passkey / 追加), A-040 (招待（invite） / 取得), A-041 (アカウント / 止める), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-074 (SSO のセッション（sid）と token / 削除)
- Promises: none
