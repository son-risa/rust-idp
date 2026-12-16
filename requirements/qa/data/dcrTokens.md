# Data model: D-013 dcrTokens
- Page: https://docs.amate.ai/idp/requirements/#dm-D-013

- Kind: コレクション. Columns: 3. Primary key: hash（IAT の hash）
- Unit notes: expires_at(秒)
- Shape: `dcrTokens: [{hash:string @pk, constraints:json(string){allowed_redirect_hosts[], allowed_grant_types[], profile}, expires_at:datetime(秒), reusable:bool}]`
- Operations that read or write it (sure): A-012 (client / 追加), A-056 (登録の鍵（Initial Access Token） / 一覧), A-057 (登録の鍵（Initial Access Token） / 追加), A-058 (登録の鍵（Initial Access Token） / 失効させる)
- Promises: none
