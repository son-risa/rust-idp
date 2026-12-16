# Objects × operations × permissions: CIBA の要求（backchannel-authentication）

## A-019 CIBA の要求（backchannel-authentication） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-019
- Type: 追加. Operation: (none). Original name: (none). Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-05 (Firebase Cloud Messaging（FCM）), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-003 accounts (sure), D-010 cibaRequests (sure), D-012 credentials (sure), D-015 fcmTokens (sure), D-027 fcmDevices (sure)
- Promises: PRM-45 (RD-45), PRM-86 (RD-86), PRM-118 (RD-118), PRM-126 (RD-126), PRM-127 (RD-127), PRM-130 (RD-130), PRM-149 (RD-149), PRM-159 (RD-159)
- Requirement detail RD-45: A request object is accepted only when the signature by the registered key, iss, aud, exp, nbf, iat and jti all match (alg none is refused).
- Requirement detail RD-86: At the token endpoint, a client can use only the grants it is allowed (allows_grant).
- Requirement detail RD-118: The rate limits (signup and recovery emails: 30 per hour per IP and 5 per hour per address; DCR: 5 per hour per IP; CIBA requests: 3 per 60 seconds per client and login_hint) are a single limit across all instances that share the same store. Concurrent requests do not get past the limit.
- Requirement detail RD-126: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- Requirement detail RD-127: The ciba:approve scope can be requested only by a client whose registered scope lists ciba:approve. Another client that asks for it at /authorize (including through PAR) or in a CIBA request is refused with invalid_scope, and a refresh cannot add ciba:approve when the original grant lacked it (the refused refresh does not use up the refresh token). Clients registered through DCR do not get it.
- Requirement detail RD-130: The data of the push that tells a device about a CIBA request carries only its type and the auth_req_id. It does not carry the scope, binding_message or authorization_details; the app fetches them again from /ciba/pending.
- Requirement detail RD-149: A CIBA auth_req_id is made from 256 random bits, so it cannot be guessed.
- Requirement detail RD-159: Rate limit records do not hold email addresses or IP addresses as they are.
- Entry 1: API の道 `POST /backchannel-authentication`
  - 認証の種類: `client 認証`
  - 条件: client が CIBA の grant を許されていること。private_key_jwt の client は署名した request object が要る。宛先が止まっているか居なければ、居ないのと同じに扱う。client と login_hint ごとの回数の上限
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:218-438, src/web/ciba.rs:326-330, src/web/ciba.rs:381-393`
