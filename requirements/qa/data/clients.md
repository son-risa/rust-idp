# Data model: D-011 clients
- Page: https://docs.amate.ai/idp/requirements/#dm-D-011

- Kind: コレクション. Columns: 1. Primary key: client_id
- Shape: `clients: [{client_id:string @pk, json:json(string){client_id, redirect_uris[], token_endpoint_auth_method, client_secret?, grant_types[], post_logout_redirect_uris[], initiate_login_uri?, dpop_bound, jwks[], jwks_uri?, require_par, require_pkce, id_token_signed_response_alg?}}]`
- Mismatch: 欄は json 1 つ。中身は Client を JSON の文字列にしたもの（13 の鍵）
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-004 (認可の要求（authorize） / 再開する), A-005 (認可の要求（authorize） / 取得), A-006 (認可の要求（authorize） / 取り消す), A-012 (client / 追加), A-014 (SSO のセッション（sid） / 削除), A-030 (アカウント（account） / 取得), A-052 (client / 一覧), A-053 (client / 取得), A-054 (client / 失効させる), A-055 (client / 更新), A-067 (client / 静的な client を移す)
- Promises: none
