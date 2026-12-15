# データモデル: D-021 profiles

- 種類: コレクション。欄の数: 7。主キー: accountId
- つながり: ~> accounts（(docId) to (accountId)）。アカウントを消すとき accounts の accountId で消し、/account で名前を読むときもその accountId で引く（`src/account_admin.rs:209; src/web/account.rs:194`）
- 結ばない欄: email: 名は email だが中身は accountId（引数をそのまま書き、呼び手は accountId を渡す）。読む所が無い
- 形: `profiles: [{accountId:string @pk, email:string, name:string?, nickname:string?, birthdate:string?, gender:string?, zoneinfo:string?, locale:string?}]`
- 読み書きする操作（確か）: A-008（SSO のセッション（sid） / ログインして code を出す）、A-016（利用者の claims（userinfo） / 取得）、A-017（利用者の profile（me/profile） / 取得）、A-018（利用者の profile（me/profile） / 更新）、A-029（アカウント / 追加）、A-030（アカウント（account） / 取得）、A-043（アカウント / 削除）
- 約束: なし
