# データモデル: D-027 fcmDevices

- 種類: コレクション。欄の数: 4。主キー: deviceId（token の SHA-256 の 16 進）
- つながり: ~> accounts（(accountId) to (accountId)）。token の持ち主。push の宛先と、新しい順に 10 台まで残す数え上げと、アカウントを消すときの消し先を accountId で引く。同じ token を別のアカウントで登録し直すと、持ち主はそのアカウントに替わる（`src/fcm.rs:181, 129, 168`）
- つながり: ~> fcmTokens（token）。古い形の fcmTokens の token をハッシュしてこの文書を引き、移す・送り分ける。同じ token を古い形で持つ別の人の文書は、登録のときに外す（`src/fcm.rs:116-118, 75, 197-199`）
- 結ばない欄: token: FCM の端末の token。外部システムの id で表が無い（文書 id はこの値の SHA-256）
- 形: `fcmDevices: [{deviceId:string @pk, accountId:string, token:string, platform:string, updatedAt:timestamp}]`
- 食い違い: 1 アカウントにつき updatedAt の新しい順に 10 台まで。登録のたびに超えた分を消す
- 読み書きする操作（確か）: A-019（CIBA の要求（backchannel-authentication） / 追加）、A-022（端末の通知先（ciba/fcm-tokens） / 追加）、A-043（アカウント / 削除）、A-070（端末への通知（FCM） / 送る）、A-073（端末の通知先（ciba/fcm-tokens） / 削除）
- 約束: なし
