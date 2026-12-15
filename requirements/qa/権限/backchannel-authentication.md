# 物×処理×権限: CIBA の要求（backchannel-authentication）

## A-019 CIBA の要求（backchannel-authentication） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-05（Firebase Cloud Messaging（FCM））、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-003 accounts（確か）、D-010 cibaRequests（確か）、D-012 credentials（確か）、D-015 fcmTokens（確か）、D-027 fcmDevices（確か）
- 約束: PRM-45（RD-45）、PRM-86（RD-86）、PRM-118（RD-118）、PRM-126（RD-126）、PRM-127（RD-127）、PRM-130（RD-130）、PRM-149（RD-149）、PRM-159（RD-159）
- 要件詳細 RD-45: request object は、登録した鍵の署名・iss・aud・exp・nbf・iat・jti が合うときだけ受ける（alg none を断る）
- 要件詳細 RD-86: token の口では、client が許された grant だけを使える（allows_grant）
- 要件詳細 RD-118: 回数の上限（登録・復旧のメールは IP ごとに 1 時間 30 通・アドレスごとに 1 時間 5 通、DCR は IP ごとに 1 時間 5 回、CIBA の要求は client と login_hint ごとに 60 秒に 3 回）は、同じ保存先を使う台が何台あっても全体で 1 つ。同時に来ても上限を超えて通さない
- 要件詳細 RD-126: 保存先が答えないとき、回数の上限のある口（登録・復旧のメール、DCR、CIBA の要求）、一度きりの引き換え（認可コード・refresh token・CIBA）、ログインの途中の状態（interaction）の使用、access token の口は、どれも通さずに拒む
- 要件詳細 RD-127: ciba:approve の scope は、登録の scope に ciba:approve が書かれた client だけが求められる。ほかの client が /authorize（PAR 経由も）や CIBA の要求で求めれば invalid_scope で断り、refresh でも元の scope に無い ciba:approve を足せない（断った refresh は refresh token を使わせない）。DCR で登録した client には付かない
- 要件詳細 RD-130: CIBA の要求を端末へ知らせる push の data には、種類と auth_req_id だけを載せ、scope・binding_message・authorization_details を載せない（アプリは /ciba/pending で取り直す）
- 要件詳細 RD-149: CIBA の auth_req_id は 256 bit の乱数から作り、推し量れない
- 要件詳細 RD-159: 回数の上限の記録に、メールのアドレスと IP をそのまま残さない
- 入口 1: API の道 `POST /backchannel-authentication`
  - 認証の種類: `client 認証`
  - 条件: client が CIBA の grant を許されていること。private_key_jwt の client は署名した request object が要る。宛先が止まっているか居なければ、居ないのと同じに扱う。client と login_hint ごとの回数の上限
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:218-438、src/web/ciba.rs:326-330、src/web/ciba.rs:381-393`
