# データモデル: D-015 fcmTokens

- 種類: コレクション。欄の数: 3。主キー: accountId
- つながり: ~> accounts（(docId) to (accountId)）。アカウントを消すとき accounts の accountId で消し、push の宛先の token もその accountId で引く（`src/account_admin.rs:208; src/fcm.rs:186`）
- 結ばない欄: token: FCM の端末の token。外部システムの id で表が無い
- 形: `fcmTokens: [{accountId:string @pk, token:string, platform:string, updatedAt:timestamp}]`
- 読み書きする操作（確か）: A-019（CIBA の要求（backchannel-authentication） / 追加）、A-022（端末の通知先（ciba/fcm-tokens） / 追加）、A-043（アカウント / 削除）、A-070（端末への通知（FCM） / 送る）、A-073（端末の通知先（ciba/fcm-tokens） / 削除）
- 約束: なし
