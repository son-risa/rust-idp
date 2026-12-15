# データモデル: D-022 refreshFamilyRevocations

- 種類: コレクション。欄の数: 1。主キー: familyId
- 形: `refreshFamilyRevocations: [{familyId:string @pk, expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-009（token（access・refresh・ID） / 発行する）
- 約束: なし
