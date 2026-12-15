# データモデル: D-002 accountLocks

- 種類: コレクション。欄の数: 1。主キー: email
- 結ばない欄: 文書 id（email）: 鍵の名に email を使うだけで、accounts を引かない
- 形: `accountLocks: [{email:string @pk, expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-029（アカウント / 追加）、A-034（passkey / 追加）、A-035（passkey / 削除）、A-038（passkey / 置換）、A-044（passkey / 削除）、A-068（passkey / 置き場を移す）
- 約束: なし
