# データモデル: D-016 fidoChallenges

- 種類: コレクション。欄の数: 3。主キー: challenge
- 結ばない欄: username: 試験の利用者名。指す表が無い（fidoCredentials.user と名で引き合うだけ）
- 形: `fidoChallenges: [{challenge:string @pk, username:string, userVerification:string, expiresAt:timestamp}]`
- 読み書きする操作（確か）: A-064（FIDO の適合試験の登録（fido/attestation） / 試しに登録する）、A-065（FIDO の適合試験の認証（fido/assertion） / 試しに認証する）
- 約束: なし
