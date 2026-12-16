# Data model: D-010 cibaRequests
- Page: https://docs.amate.ai/idp/requirements/#dm-D-010

- Kind: コレクション. Columns: 7. Primary key: auth_req_id
- Relation: ~> accounts ((account) to (accountId)). 承認済みの要求で accounts を accountId で引き、凍結を見る（呼ぶ所と、呼び先の ensure_account_active）。未解決の要求を探して重複を除くときも accountId で引く (`src/grants.rs:618, 640, 181-194; src/web/ciba.rs:349`)
- Relation: ~> clients|static_clients (clientId). poll した client と突き合わせる (`src/grants.rs:591`)
- Shape: `cibaRequests: [{auth_req_id:string @pk, clientId:string, account:string, scope:string, bindingMessage:string, status:"pending"|"approved"|"denied", expiresAt:timestamp, authorizationDetails:string(JSON)?}]`
- Operations that read or write it (sure): A-009 (token（access・refresh・ID） / 発行する), A-019 (CIBA の要求（backchannel-authentication） / 追加), A-020 (CIBA の要求（ciba） / 一覧), A-021 (CIBA の要求（ciba/history） / 一覧), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-025 (CIBA の要求（ciba） / 拒否する), A-069 (期限の切れた記録 / 掃除する)
- Promises: none
