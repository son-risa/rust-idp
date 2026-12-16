# Objects × operations × permissions: 認可の要求の預け（par）

## A-015 認可の要求の預け（par） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-015
- Type: 追加. Operation: (none). Original name: par. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-020 parRequests (sure)
- Promises: PRM-9 (RD-9), PRM-11 (RD-11), PRM-29 (RD-29), PRM-39 (RD-39), PRM-45 (RD-45), PRM-105 (RD-105), PRM-123 (RD-123), PRM-127 (RD-127), PRM-133 (RD-133), PRM-134 (RD-134)
- Requirement detail RD-9: The jti of a client_assertion is accepted only once.
- Requirement detail RD-11: A PAR request_uri is exchanged for a code only once (only one even when concurrent).
- Requirement detail RD-29: A code for which authorize or PAR named a dpop_jkt is exchanged for tokens only with a DPoP proof from the same key.
- Requirement detail RD-39: A PAR request_uri can be used at /authorize only by the client that pushed it.
- Requirement detail RD-45: A request object is accepted only when the signature by the registered key, iss, aud, exp, nbf, iat and jti all match (alg none is refused).
- Requirement detail RD-105: A pushed PAR request and a nonce cannot be used after they expire (an expired nonce key can be accepted again).
- Requirement detail RD-123: One rust-idp claims only one issuer. It does not accept a request object or client_assertion whose aud is not its own issuer, nor an id_token_hint whose iss is not its own issuer.
- Requirement detail RD-127: The ciba:approve scope can be requested only by a client whose registered scope lists ciba:approve. Another client that asks for it at /authorize (including through PAR) or in a CIBA request is refused with invalid_scope, and a refresh cannot add ciba:approve when the original grant lacked it (the refused refresh does not use up the refresh token). Clients registered through DCR do not get it.
- Requirement detail RD-133: /par removes the client credentials (client_assertion, client_assertion_type, client_secret) from the pushed request before storing it, and keeps the other values unchanged.
- Requirement detail RD-134: For a client registered to require pushed authorization requests, /authorize refuses a request that does not come through a request_uri with invalid_request and issues no code. A request that comes through a request_uri proceeds with the pushed values only; values placed on the front channel, such as scope or code_challenge, do not override them.
- Entry 1: API の道 `POST /par`
  - 認証の種類: `client 認証、DPoP（任意）`
  - 条件: client 認証が通ること。request_uri を含む要求は断る。request object があれば署名を確かめる。作った request_uri はその client だけが /authorize で使える
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1016-1105`
