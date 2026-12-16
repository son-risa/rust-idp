# Data model: D-017 fidoCredentials
- Page: https://docs.amate.ai/idp/requirements/#dm-D-017

- Kind: コレクション. Columns: 9. Primary key: credId
- Unlinked column: user: 試験の利用者名。指す表が無い
- Shape: `fidoCredentials: [{credId:string @pk, user:string, credId:string, signCount:int, kty:"es256"|"rs256"|"rs1"|"ed25519", x:string?, y:string?, n:string?, e:string?, pk:string?}]`
- Mismatch: 鍵の欄は kty で変わる（es256 は x・y、rs256・rs1 は n・e、ed25519 は pk）
- Operations that read or write it (sure): A-064 (FIDO の適合試験の登録（fido/attestation） / 試しに登録する), A-065 (FIDO の適合試験の認証（fido/assertion） / 試しに認証する)
- Promises: none
