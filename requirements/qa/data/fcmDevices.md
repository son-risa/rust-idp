# Data model: D-027 fcmDevices
- Page: https://docs.amate.ai/idp/requirements/#dm-D-027

- Kind: コレクション. Columns: 4. Primary key: deviceId（token の SHA-256 の 16 進）
- Relation: ~> accounts ((accountId) to (accountId)). token の持ち主。push の宛先と、新しい順に 10 台まで残す数え上げと、アカウントを消すときの消し先を accountId で引く。同じ token を別のアカウントで登録し直すと、持ち主はそのアカウントに替わる (`src/fcm.rs:181, 129, 168`)
- Relation: ~> fcmTokens (token). 古い形の fcmTokens の token をハッシュしてこの文書を引き、移す・送り分ける。同じ token を古い形で持つ別の人の文書は、登録のときに外す (`src/fcm.rs:116-118, 75, 197-199`)
- Unlinked column: token: FCM の端末の token。外部システムの id で表が無い（文書 id はこの値の SHA-256）
- Shape: `fcmDevices: [{deviceId:string @pk, accountId:string, token:string, platform:string, updatedAt:timestamp}]`
- Mismatch: 1 アカウントにつき updatedAt の新しい順に 10 台まで。登録のたびに超えた分を消す
- Operations that read or write it (sure): A-019 (CIBA の要求（backchannel-authentication） / 追加), A-022 (端末の通知先（ciba/fcm-tokens） / 追加), A-043 (アカウント / 削除), A-070 (端末への通知（FCM） / 送る), A-073 (端末の通知先（ciba/fcm-tokens） / 削除)
- Promises: none
