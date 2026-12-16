# Data model: D-003 accounts
- Page: https://docs.amate.ai/idp/requirements/#dm-D-003

- Kind: コレクション. Columns: 13. Primary key: email
- Relation: ~> credentials (credentialId). 古い形の 1 本。credentials の id と突き合わせる (`src/registration.rs:549-551, 776`)
- Relation: ~> credentials (recoveredWith). 復旧で足した passkey の id と突き合わせる (`src/web/account.rs:24`)
- Unlinked column: email: 文書 id と同じ値を欄にも持つ（credential_fields を写す）
- Shape: `accounts: [{email:string @pk, accountId:string @unique, disabled:bool, verified:bool, credentialsMigrated:bool, createdAt:timestamp, recoveredAt:timestamp?, recoveredWith:string?, credentialId:string, pubX:string, pubY:string, signCount:int, aaguid:string}]`
- Shape: `// credentialId・pubX・pubY・signCount・aaguid は前の版が読む古い形の passkey 1 本`
- Operations that read or write it (sure): A-008 (SSO のセッション（sid） / ログインして code を出す), A-009 (token（access・refresh・ID） / 発行する), A-018 (利用者の profile（me/profile） / 更新), A-019 (CIBA の要求（backchannel-authentication） / 追加), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-027 (登録の申し込み（signup） / 取得), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加), A-030 (アカウント（account） / 取得), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加), A-033 (passkey を足す challenge（account/passkeys/options） / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-037 (復旧の challenge（recover/options） / 追加), A-038 (passkey / 置換), A-039 (招待（invites） / 追加), A-040 (招待（invite） / 取得), A-041 (アカウント / 止める), A-042 (アカウント / 更新), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-049 (アカウント / 一覧), A-050 (アカウント / 取得), A-068 (passkey / 置き場を移す), A-074 (SSO のセッション（sid）と token / 削除)
- Promises: none
