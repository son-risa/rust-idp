# データモデル: D-018 interactions

- 種類: コレクション。欄の数: 6。主キー: uid
- 単位の注: authTime(秒)
- つながり: ~> accounts（(accountId) to (accountId)）。accounts から引いたアカウントの accountId を書く（`src/web/login.rs:236, 169`）
- つながり: ~> parRequests（requestUri）。urn の接頭辞を外した値が parRequests の id（`src/web/oidc.rs:327, 441; src/par.rs:84-88`）
- 結ばない欄: browserBinding: cookie の秘密の hash。指す表が無い
- 形: `interactions: [{uid:string @pk, rawQuery:string, browserBinding:string, expiresAt:timestamp, accountId:string?, authTime:datetime(秒)?, requestUri:string?}]`
- 読み書きする操作（確か）: A-003（認可の要求（authorize） / 追加）、A-004（認可の要求（authorize） / 再開する）、A-005（認可の要求（authorize） / 取得）、A-006（認可の要求（authorize） / 取り消す）、A-008（SSO のセッション（sid） / ログインして code を出す）、A-026（登録の申し込み（signup） / 確かめのメールを送る）、A-029（アカウント / 追加）、A-036（復旧の申し込み（recover） / 復旧のメールを送る）、A-038（passkey / 置換）
- 約束: なし
