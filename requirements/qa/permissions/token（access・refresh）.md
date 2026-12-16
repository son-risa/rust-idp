# Objects × operations × permissions: token（access・refresh）

## A-010 token（access・refresh） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-010
- Type: 取得. Operation: (none). Original name: introspect. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 条件つき / 仕組み 該当しない
- When refused: 見えない
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-001 accessTokens (sure)
- Promises: PRM-63 (RD-63), PRM-64 (RD-64), PRM-103 (RD-103), PRM-104 (RD-104), PRM-126 (RD-126)
- Requirement detail RD-63: Introspection can be used only by the client the token was issued to or by a resource server in INTROSPECTION_CLIENT_IDS. Everyone else gets only active=false.
- Requirement detail RD-64: Introspection and mandate consumption are limited to confidential clients.
- Requirement detail RD-103: The Store (memory) does not let expired access tokens, interactions or codes be read.
- Requirement detail RD-104: The Store (Firestore) does not let expired access tokens be read.
- Requirement detail RD-126: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- Entry 1: API の道 `POST /introspect`
  - 認証の種類: `client 認証（confidential に限る）`
  - 条件: confidential な client が、自分に出た access token を引ける。INTROSPECTION_CLIENT_IDS に載った client は、ほかの client に出た token も引ける。それ以外と、無効・不明・失効の token には active=false だけ返す
  - 関係の決まり方: 自: token の client_id が呼び手と同じ。他: 呼び手が INTROSPECTION_CLIENT_IDS に載っているときだけ（may_inspect）
  - 確かめ方: handler と試験（src/web/oidc.rs:2824）を読んだ
  - 根拠: `src/web/oidc.rs:628-654, src/web/oidc.rs:570-590`
  - Settings that apply: ST-023 (env:INTROSPECTION_CLIENT_IDS)

## A-013 token（access・refresh） × 失効させる
- Page: https://docs.amate.ai/idp/requirements/#op-A-013
- Type: 動作. Operation: 失効させる. Original name: revoke. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 断 / 仕組み 該当しない
- When refused: 見えない
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-001 accessTokens (sure), D-023 refreshTokens (sure)
- Promises: PRM-15 (RD-15), PRM-16 (RD-16), PRM-25 (RD-25), PRM-120 (RD-120)
- Requirement detail RD-15: A revoked access token is not accepted afterwards at any endpoint (RFC 7009).
- Requirement detail RD-16: Revocation removes only tokens issued to the calling client itself. For another client's token or an unknown token it returns 200 and does nothing.
- Requirement detail RD-25: When a token was revoked but could not be deleted, revocation returns 503 instead of 200 (so the RP does not wrongly believe it is dead).
- Requirement detail RD-120: A token removed by revocation, a session removed by logout, and the sessions and tokens of a disabled account stop being accepted immediately on other instances too.
- Entry 1: API の道 `POST /revoke`
  - 認証の種類: `client 認証（public も可）`
  - 条件: 自分に出た access token・refresh token だけを消す。ほかの client の token や不明な token でも 200 を返して何もしない
  - 関係の決まり方: 自: token の client_id が呼んだ client と同じ
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:707-750`
