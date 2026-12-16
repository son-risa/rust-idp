# Objects × operations × permissions: 署名の公開鍵（jwks）

## A-002 署名の公開鍵（jwks） × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-002
- Type: 一覧. Operation: (none). Original name: (none). Via: 全体
- Permissions: 匿名 可 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 可 / 仕組み 該当しない
- Promises: PRM-51 (RD-51)
- Requirement detail RD-51: The signature of an id_token can be verified with the OP's JWKS, and the kid is the JWK thumbprint.
- Entry 1: API の道 `GET /jwks`
  - 認証の種類: `無し`
  - 条件: 誰でも読める。RS も署名の確かめに使う
  - 確かめ方: src/web/mod.rs:337
  - 根拠: `src/web/oidc.rs:64`
