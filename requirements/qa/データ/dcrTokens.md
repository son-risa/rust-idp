# データモデル: D-013 dcrTokens

- 種類: コレクション。欄の数: 3。主キー: hash（IAT の hash）
- 単位の注: expires_at(秒)
- 形: `dcrTokens: [{hash:string @pk, constraints:json(string){allowed_redirect_hosts[], allowed_grant_types[], profile}, expires_at:datetime(秒), reusable:bool}]`
- 読み書きする操作（確か）: A-012（client / 追加）、A-056（登録の鍵（Initial Access Token） / 一覧）、A-057（登録の鍵（Initial Access Token） / 追加）、A-058（登録の鍵（Initial Access Token） / 失効させる）
- 約束: なし
