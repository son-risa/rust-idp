# データモデル: D-008 authCodes

- 種類: コレクション。欄の数: 15。主キー: code
- 単位の注: authTime(秒)
- つながり: ~> accounts（(accountId) to (accountId)）。token で accounts を accountId で引き、凍結を見る（呼ぶ所と、呼び先の ensure_account_active）（`src/grants.rs:311, 347, 181-194`）
- つながり: ~> clients|static_clients（clientId）。token で認証した client と突き合わせる（`src/grants.rs:226`）
- つながり: ~> accessTokens（issuedAccessToken）。再利用のとき、この id で accessTokens を消す（`src/firestore_store.rs:286-287`）
- つながり: ~> refreshTokens（issuedRefreshToken）。再利用のとき、この id から refreshTokens の系列を消す（`src/firestore_store.rs:291-292`）
- 結ばない欄: dpopJkt: DPoP 鍵の拇印。指す表が無い
- 結ばない欄: nonce: RP が付けた値。id でない
- 形: `authCodes: [{code:string @pk, clientId:string, accountId:string, redirectUri:string, scope:string, authTime:datetime(秒), expiresAt:timestamp, used:bool, nonce:string?, codeChallenge:string?, codeChallengeMethod:string?, acr:string?, dpopJkt:string?, resource:string?, issuedAccessToken:string?, issuedRefreshToken:string?}]`
- 読み書きする操作（確か）: A-003（認可の要求（authorize） / 追加）、A-004（認可の要求（authorize） / 再開する）、A-009（token（access・refresh・ID） / 発行する）
- 約束: なし
