# Data model: D-016 fidoChallenges
- Page: https://docs.amate.ai/idp/requirements/#dm-D-016

- Kind: コレクション. Columns: 3. Primary key: challenge
- Unlinked column: username: 試験の利用者名。指す表が無い（fidoCredentials.user と名で引き合うだけ）
- Shape: `fidoChallenges: [{challenge:string @pk, username:string, userVerification:string, expiresAt:timestamp}]`
- Operations that read or write it (sure): A-064 (FIDO の適合試験の登録（fido/attestation） / 試しに登録する), A-065 (FIDO の適合試験の認証（fido/assertion） / 試しに認証する)
- Promises: none
