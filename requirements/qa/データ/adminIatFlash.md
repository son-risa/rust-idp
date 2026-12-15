# データモデル: D-005 adminIatFlash

- 種類: コレクション。欄の数: 3。主キー: flash_id
- 単位の注: expires_at(秒)
- つながり: ~> accounts（(minted_by) to (accountId)）。発行した管理者の accountId を書き、見る管理者と突き合わせて、発行した人にだけ見せる（`src/web/admin.rs:1390, 1442`）
- 結ばない欄: raw_token: 生の IAT。hash を取れば dcrTokens の id になるが、ここでは引かない
- 形: `adminIatFlash: [{flash_id:string @pk, raw_token:string, expires_at:datetime(秒), minted_by:string}]`
- 読み書きする操作（確か）: A-057（登録の鍵（Initial Access Token） / 追加）、A-059（登録の鍵の生の値（iats/flash） / 一度だけ見せる）
- 約束: なし
