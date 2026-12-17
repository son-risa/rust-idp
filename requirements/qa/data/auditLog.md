# Data model: D-007 auditLog
- Page: https://docs.amate.ai/idp/requirements/#dm-D-007

- Kind: コレクション. Columns: 5. Primary key: UUID v4（自動）
- Unlinked column: actor: "cli"・管理者の accountId・"client:<client_id>" が混ざる
- Unlinked column: target: accountId・client_id・IAT の hash などが操作で変わる
- Shape: `auditLog: [{id:uuid @pk, actor:string, action:string, target:string, detail:string, at:timestamp}]`
- Operations that read or write it (sure): A-034 (passkey / 追加), A-035 (passkey / 削除), A-038 (passkey / 追加), A-041 (アカウント / 止める), A-042 (アカウント / 更新), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-045 (管理者（admins） / 追加), A-046 (管理者（admins） / 削除), A-050 (アカウント / 取得), A-051 (監査の記録（audit） / 一覧), A-054 (client / 失効させる), A-055 (client / 更新), A-057 (登録の鍵（Initial Access Token） / 追加), A-058 (登録の鍵（Initial Access Token） / 失効させる), A-072 (監査の記録（audit） / 追加), A-074 (SSO のセッション（sid）と token / 削除)
- Cross-cutting table (many operations pass through it)
- Promises: none
