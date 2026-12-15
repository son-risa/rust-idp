# データモデル: D-023 refreshTokens

- 種類: コレクション。欄の数: 11。主キー: token
- 単位の注: authTime(秒)
- つながり: ~> accounts（(accountId) to (accountId)）。Store::revoke_account と、refresh で accounts を accountId で引いて凍結を見る所（呼ぶ所と、呼び先の ensure_account_active）（`src/firestore_store.rs:549, 551; src/grants.rs:449, 547, 181-194`）
- つながり: ~> clients|static_clients（clientId）。refresh した client と突き合わせる（`src/grants.rs:389`）
- つながり: ~> refreshFamilyRevocations（familyId）。系列の札を引く（`src/grants.rs:420; src/firestore_store.rs:461`）
- つながり: ~> refreshTokens（replacedBy）。失効のとき replacedBy を辿る（`src/firestore_store.rs:98`）
- 結ばない欄: jkt: DPoP 鍵の拇印。指す表が無い
- 形: `refreshTokens: [{token:string @pk, clientId:string, accountId:string, scope:string, expiresAt:timestamp, resource:string?, jkt:string?, acr:string?, authTime:datetime(秒)?, familyId:string, used:bool, replacedBy:string?}]`
- 読み書きする操作（確か）: A-009（token（access・refresh・ID） / 発行する）、A-013（token（access・refresh） / 失効させる）、A-035（passkey / 削除）、A-038（passkey / 置換）、A-041（アカウント / 止める）、A-043（アカウント / 削除）、A-044（passkey / 削除）、A-074（SSO のセッション（sid）と token / 削除）
- 約束: なし
