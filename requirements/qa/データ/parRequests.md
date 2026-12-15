# データモデル: D-020 parRequests

- 種類: コレクション。欄の数: 3。主キー: request_uri の id
- つながり: ~> clients|static_clients（clientId）。authorize の client_id と突き合わせる（`src/web/oidc.rs:156-157`）
- 形: `parRequests: [{id:string @pk, clientId:string, params:string(urlencoded), expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-003（認可の要求（authorize） / 追加）、A-004（認可の要求（authorize） / 再開する）、A-015（認可の要求の預け（par） / 追加）
- 約束: なし
