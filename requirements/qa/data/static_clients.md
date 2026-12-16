# Data model: D-026 static_clients
- Page: https://docs.amate.ai/idp/requirements/#dm-D-026

- Kind: 外の物. Columns: 0. Primary key: client_id
- Shape: `static_clients: 起動時に環境変数（FAPI1_*・FAPI2_*）から Provider.clients に積む Client。resolve_client が clients より先に見る`
- Mismatch: DB に無い。本番は環境変数を置かないので空
- Operations that read or write it (likely): A-003 (認可の要求（authorize） / 追加), A-004 (認可の要求（authorize） / 再開する), A-005 (認可の要求（authorize） / 取得), A-006 (認可の要求（authorize） / 取り消す), A-014 (SSO のセッション（sid） / 削除), A-030 (アカウント（account） / 取得)
- Promises: none
