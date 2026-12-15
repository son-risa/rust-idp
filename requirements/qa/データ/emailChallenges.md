# データモデル: D-014 emailChallenges

- 種類: コレクション。欄の数: 6。主キー: token
- つながり: ~> accounts（email）。覗いた email で accounts を引く（`src/web/register.rs:212-213; src/registration.rs:498, 445`）
- つながり: ~> interactions（uid）。uid で interactions を引いてログインを済ませる（`src/registration.rs:94; src/web/mod.rs:186`）
- 結ばない欄: clientId: /account の URL に写すだけで、clients を引くのは次の要求
- 結ばない欄: returnTo: 戻り先の URL。id でない
- 形: `emailChallenges: [{token:string @pk, email:string, expiresAt:timestamp, purpose:"recovery"?, returnTo:string?, uid:string?, clientId:string?}]`
- 読み書きする操作（確か）: A-026（登録の申し込み（signup） / 確かめのメールを送る）、A-027（登録の申し込み（signup） / 取得）、A-028（登録の challenge（signup/passkey/options） / 追加）、A-029（アカウント / 追加）、A-036（復旧の申し込み（recover） / 復旧のメールを送る）、A-037（復旧の challenge（recover/options） / 追加）、A-038（passkey / 置換）、A-039（招待（invites） / 追加）、A-040（招待（invite） / 取得）
- 約束: なし
