# データモデル: D-017 fidoCredentials

- 種類: コレクション。欄の数: 9。主キー: credId
- 結ばない欄: user: 試験の利用者名。指す表が無い
- 形: `fidoCredentials: [{credId:string @pk, user:string, credId:string, signCount:int, kty:"es256"|"rs256"|"rs1"|"ed25519", x:string?, y:string?, n:string?, e:string?, pk:string?}]`
- 食い違い: 鍵の欄は kty で変わる（es256 は x・y、rs256・rs1 は n・e、ed25519 は pk）
- 読み書きする操作（確か）: A-064（FIDO の適合試験の登録（fido/attestation） / 試しに登録する）、A-065（FIDO の適合試験の認証（fido/assertion） / 試しに認証する）
- 約束: なし
