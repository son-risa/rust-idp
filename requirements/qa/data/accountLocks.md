# Data model: D-002 accountLocks
- Page: https://docs.amate.ai/idp/requirements/#dm-D-002

- Kind: コレクション. Columns: 1. Primary key: email
- Unlinked column: 文書 id（email）: 鍵の名に email を使うだけで、accounts を引かない
- Shape: `accountLocks: [{email:string @pk, expiresAt:timestamp}]`
- Operations that read or write it (sure): A-029 (アカウント / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-038 (passkey / 置換), A-044 (passkey / 削除), A-068 (passkey / 置き場を移す)
- Promises: none
