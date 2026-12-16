# Objects × operations × permissions: 支払いの委任（mandate）

## A-011 支払いの委任（mandate） × 使い切る
- Page: https://docs.amate.ai/idp/requirements/#op-A-011
- Type: 動作. Operation: 使い切る. Original name: oauth/mandate/consume. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 条件つき / RP (自分のでない物) 条件つき / 仕組み 該当しない
- When refused: 見えない
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-07 (client の jwks_uri（RP の公開鍵の置き場）)
- Tables written: D-001 accessTokens (sure)
- Promises: PRM-5 (RD-5), PRM-64 (RD-64), PRM-65 (RD-65)
- Requirement detail RD-5: An access token's mandate can be consumed only once (compare-and-swap).
- Requirement detail RD-64: Introspection and mandate consumption are limited to confidential clients.
- Requirement detail RD-65: Mandate consumption, too, is limited to the client the token was issued to or a resource server in INTROSPECTION_CLIENT_IDS.
- Entry 1: API の道 `POST /oauth/mandate/consume`
  - 認証の種類: `client 認証（confidential に限る）`
  - 条件: confidential な client が、自分に出た access token の mandate を 1 度だけ使い切る（CAS）。INTROSPECTION_CLIENT_IDS に載った client は、ほかの client に出た token のものも使い切れる。それ以外には consumed=false だけ返す
  - 関係の決まり方: 自: token の client_id が呼び手と同じ。他: 呼び手が INTROSPECTION_CLIENT_IDS に載っているときだけ（may_inspect）
  - 確かめ方: handler と試験（src/web/oidc.rs:2824）を読んだ
  - 根拠: `src/web/oidc.rs:658-700, src/web/oidc.rs:579-590`
  - Settings that apply: ST-023 (env:INTROSPECTION_CLIENT_IDS)
