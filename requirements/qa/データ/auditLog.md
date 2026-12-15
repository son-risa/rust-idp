# データモデル: D-007 auditLog

- 種類: コレクション。欄の数: 5。主キー: UUID v4（自動）
- 結ばない欄: actor: "cli"・管理者の accountId・"client:<client_id>" が混ざる
- 結ばない欄: target: accountId・client_id・IAT の hash などが操作で変わる
- 形: `auditLog: [{id:uuid @pk, actor:string, action:string, target:string, detail:string, at:timestamp}]`
- 読み書きする操作（確か）: A-034（passkey / 追加）、A-035（passkey / 削除）、A-038（passkey / 置換）、A-041（アカウント / 止める）、A-042（アカウント / 更新）、A-043（アカウント / 削除）、A-044（passkey / 削除）、A-045（管理者（admins） / 追加）、A-046（管理者（admins） / 削除）、A-050（アカウント / 取得）、A-051（監査の記録（audit） / 一覧）、A-054（client / 失効させる）、A-055（client / 更新）、A-057（登録の鍵（Initial Access Token） / 追加）、A-058（登録の鍵（Initial Access Token） / 失効させる）、A-072（監査の記録（audit） / 追加）、A-074（SSO のセッション（sid）と token / 削除）
- 横断の表（多くの操作が通る）
- 約束: なし
