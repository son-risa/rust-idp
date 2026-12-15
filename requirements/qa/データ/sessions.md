# データモデル: D-024 sessions

- 種類: コレクション。欄の数: 3。主キー: sid
- 単位の注: authTime(秒)
- つながり: ~> accounts（(accountId) to (accountId)）。Store::revoke_account。accounts の accountId で引いて消す（`src/firestore_store.rs:547, 551`）
- 形: `sessions: [{sid:string @pk, accountId:string, authTime:datetime(秒), expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-003（認可の要求（authorize） / 追加）、A-008（SSO のセッション（sid） / ログインして code を出す）、A-014（SSO のセッション（sid） / 削除）、A-027（登録の申し込み（signup） / 取得）、A-029（アカウント / 追加）、A-032（SSO のセッション（sid） / 追加）、A-034（passkey / 追加）、A-035（passkey / 削除）、A-036（復旧の申し込み（recover） / 復旧のメールを送る）、A-038（passkey / 置換）、A-040（招待（invite） / 取得）、A-041（アカウント / 止める）、A-043（アカウント / 削除）、A-044（passkey / 削除）、A-074（SSO のセッション（sid）と token / 削除）
- 約束: なし
