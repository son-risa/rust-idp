# データモデル: D-026 static_clients

- 種類: 外の物。欄の数: 0。主キー: client_id
- 形: `static_clients: 起動時に環境変数（FAPI1_*・FAPI2_*）から Provider.clients に積む Client。resolve_client が clients より先に見る`
- 食い違い: DB に無い。本番は環境変数を置かないので空
- 読み書きする操作（見込み）: A-003（認可の要求（authorize） / 追加）、A-004（認可の要求（authorize） / 再開する）、A-005（認可の要求（authorize） / 取得）、A-006（認可の要求（authorize） / 取り消す）、A-014（SSO のセッション（sid） / 削除）、A-030（アカウント（account） / 取得）
- 約束: なし
