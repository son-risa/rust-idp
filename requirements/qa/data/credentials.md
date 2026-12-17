# Data model: D-012 credentials
- Page: https://docs.amate.ai/idp/requirements/#dm-D-012

- Kind: コレクション. Columns: 8. Primary key: credentialId
- Relation: ~> accounts ((accountId) to (accountId)). 引いた passkey の accountId をアカウントと突き合わせる (`src/registration.rs:491, 463`)
- Unlinked column: email: 書くだけで読まない（引くのは accountId）
- Shape: `credentials: [{credentialId:string @pk, email:string, accountId:string, pubX:string, pubY:string, signCount:int, aaguid:string, createdAt:timestamp, lastUsedAt:timestamp?}]`
- Operations that read or write it (sure): A-008 (SSO のセッション（sid） / ログインして code を出す), A-019 (CIBA の要求（backchannel-authentication） / 追加), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-027 (登録の申し込み（signup） / 取得), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加), A-030 (アカウント（account） / 取得), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加), A-033 (passkey を足す challenge（account/passkeys/options） / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-037 (復旧の challenge（recover/options） / 追加), A-038 (passkey / 追加), A-039 (招待（invites） / 追加), A-040 (招待（invite） / 取得), A-043 (アカウント / 削除), A-049 (アカウント / 一覧), A-050 (アカウント / 取得), A-068 (passkey / 置き場を移す)
- Operations that read or write it (likely): A-044 (passkey / 削除)
- Promises: none
