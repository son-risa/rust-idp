# Data model: D-020 parRequests
- Page: https://docs.amate.ai/idp/requirements/#dm-D-020

- Kind: コレクション. Columns: 3. Primary key: request_uri の id
- Relation: ~> clients|static_clients (clientId). authorize の client_id と突き合わせる (`src/web/oidc.rs:156-157`)
- Shape: `parRequests: [{id:string @pk, clientId:string, params:string(urlencoded), expiresAt:timestamp}]`
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-004 (認可の要求（authorize） / 再開する), A-015 (認可の要求の預け（par） / 追加)
- Promises: none
