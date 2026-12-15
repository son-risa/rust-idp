# 物×処理×権限: CIBA の要求（ciba/history）

## A-021 CIBA の要求（ciba/history） × 一覧
- 型: 一覧。処理: （無し）。元の名: 答えた要求の履歴。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-009 cibaHistory（確か）、D-010 cibaRequests（確か）
- 約束: PRM-128（RD-128）、PRM-129（RD-129）
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-129: 承認待ちの一覧（/ciba の画面と /ciba/pending）と答えた要求の履歴（/ciba/history）は、名乗った利用者宛ての要求だけを返す
- 入口 1: API の道 `GET /ciba/history`
  - 認証の種類: `access token`
  - 条件: token の本人宛ての履歴だけ。ついでに期限切れを片づける
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:117-154`
