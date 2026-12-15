# データモデル: D-019 nonces

- 種類: コレクション。欄の数: 1。主キー: "<種類>:<jti>"（dpop:・cjwt:・jar:）
- 結ばない欄: 文書 id の jti: 外から来た JWT の id。指す表が無い
- 形: `nonces: [{key:string @pk, expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-003（認可の要求（authorize） / 追加）、A-009（token（access・refresh・ID） / 発行する）、A-015（認可の要求の預け（par） / 追加）、A-019（CIBA の要求（backchannel-authentication） / 追加）
- 横断の表（多くの操作が通る）
- 約束: なし
