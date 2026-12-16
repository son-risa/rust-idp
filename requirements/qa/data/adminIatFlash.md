# Data model: D-005 adminIatFlash
- Page: https://docs.amate.ai/idp/requirements/#dm-D-005

- Kind: コレクション. Columns: 3. Primary key: flash_id
- Unit notes: expires_at(秒)
- Relation: ~> accounts ((minted_by) to (accountId)). 発行した管理者の accountId を書き、見る管理者と突き合わせて、発行した人にだけ見せる (`src/web/admin.rs:1390, 1442`)
- Unlinked column: raw_token: 生の IAT。hash を取れば dcrTokens の id になるが、ここでは引かない
- Shape: `adminIatFlash: [{flash_id:string @pk, raw_token:string, expires_at:datetime(秒), minted_by:string}]`
- Operations that read or write it (sure): A-057 (登録の鍵（Initial Access Token） / 追加), A-059 (登録の鍵の生の値（iats/flash） / 一度だけ見せる)
- Promises: none
