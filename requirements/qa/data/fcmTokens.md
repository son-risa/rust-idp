# Data model: D-015 fcmTokens
- Page: https://docs.amate.ai/idp/requirements/#dm-D-015

- Kind: コレクション. Columns: 3. Primary key: accountId
- Relation: ~> accounts ((docId) to (accountId)). アカウントを消すとき accounts の accountId で消し、push の宛先の token もその accountId で引く (`src/account_admin.rs:208; src/fcm.rs:186`)
- Unlinked column: token: FCM の端末の token。外部システムの id で表が無い
- Shape: `fcmTokens: [{accountId:string @pk, token:string, platform:string, updatedAt:timestamp}]`
- Operations that read or write it (sure): A-019 (CIBA の要求（backchannel-authentication） / 追加), A-022 (端末の通知先（ciba/fcm-tokens） / 追加), A-043 (アカウント / 削除), A-070 (端末への通知（FCM） / 送る), A-073 (端末の通知先（ciba/fcm-tokens） / 削除)
- Promises: none
