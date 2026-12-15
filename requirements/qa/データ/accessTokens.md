# データモデル: D-001 accessTokens

- 種類: コレクション。欄の数: 10。主キー: token
- 単位の注: authTime(秒)
- つながり: ~> accounts（(accountId) to (accountId)）。Store::revoke_account。凍結・削除・passkey の削除・復旧で、accounts の accountId を鍵に accessTokens を引いて消す（`src/firestore_store.rs:548, 551`）
- つながり: ~> clients|static_clients（clientId）。revoke で認証した client と clientId を突き合わせる（`src/web/oidc.rs:740`）
- 結ばない欄: jkt: DPoP 鍵の拇印。指す表が無い
- 結ばない欄: aud: resource の URI。id でない
- 形: `accessTokens: [{token:string @pk, clientId:string, accountId:string, scope:string, expiresAt:timestamp, jkt:string?, aud:string?, acr:string?, authTime:datetime(秒)?, authorizationDetails:string(JSON)?, mandateConsumed:bool?}]`
- 読み書きする操作（確か）: A-009（token（access・refresh・ID） / 発行する）、A-010（token（access・refresh） / 取得）、A-011（支払いの委任（mandate） / 使い切る）、A-013（token（access・refresh） / 失効させる）、A-035（passkey / 削除）、A-038（passkey / 置換）、A-041（アカウント / 止める）、A-043（アカウント / 削除）、A-044（passkey / 削除）、A-074（SSO のセッション（sid）と token / 削除）
- 約束: なし
