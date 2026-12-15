# 物×処理×権限: 認可の要求の預け（par）

## A-015 認可の要求の預け（par） × 追加
- 型: 追加。処理: （無し）。元の名: par。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-020 parRequests（確か）
- 約束: PRM-9（RD-9）、PRM-11（RD-11）、PRM-29（RD-29）、PRM-39（RD-39）、PRM-45（RD-45）、PRM-105（RD-105）、PRM-123（RD-123）、PRM-127（RD-127）、PRM-133（RD-133）、PRM-134（RD-134）
- 要件詳細 RD-9: client_assertion の jti は 1 度だけ受ける
- 要件詳細 RD-11: PAR の request_uri は 1 度だけ code に換わる（並走でも 1 本）
- 要件詳細 RD-29: authorize・PAR で dpop_jkt を指したコードは、同じ鍵の DPoP proof でしか token に換わらない
- 要件詳細 RD-39: PAR の request_uri は、それを預けた client だけが /authorize で使える
- 要件詳細 RD-45: request object は、登録した鍵の署名・iss・aud・exp・nbf・iat・jti が合うときだけ受ける（alg none を断る）
- 要件詳細 RD-105: PAR の預けと nonce は期限が切れたら使えない（nonce は切れた鍵をまた受けられる）
- 要件詳細 RD-123: 1 つの rust-idp は 1 つの issuer だけを名乗る。aud が自分の issuer でない request object・client_assertion と、iss が自分の issuer でない id_token_hint は受けない
- 要件詳細 RD-127: ciba:approve の scope は、登録の scope に ciba:approve が書かれた client だけが求められる。ほかの client が /authorize（PAR 経由も）や CIBA の要求で求めれば invalid_scope で断り、refresh でも元の scope に無い ciba:approve を足せない（断った refresh は refresh token を使わせない）。DCR で登録した client には付かない
- 要件詳細 RD-133: /par は、預ける要求から client の資格情報（client_assertion・client_assertion_type・client_secret）を除いてから保存し、ほかの値は変えずに保つ
- 要件詳細 RD-134: PAR を必須にした client では、/authorize は request_uri を経ない要求を invalid_request で断り、code を出さない。request_uri で来た要求は預けた値だけで進み、フロントチャネルに並べた scope・code_challenge などで上書きしない
- 入口 1: API の道 `POST /par`
  - 認証の種類: `client 認証、DPoP（任意）`
  - 条件: client 認証が通ること。request_uri を含む要求は断る。request object があれば署名を確かめる。作った request_uri はその client だけが /authorize で使える
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1016-1105`
