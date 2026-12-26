# Objects × operations × permissions: 利用者の claims（userinfo）

## A-016 利用者の claims（userinfo） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-016
- Type: 取得. Operation: (none). Original name: userinfo. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 該当しない / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 該当しない / RP (自分の物) 可 / RP (自分のでない物) 条件つき / 仕組み 該当しない
- When refused: 断る
- Screens: SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-004 accountsByUuid (sure), D-021 profiles (sure)
- Promises: PRM-8 (RD-8), PRM-28 (RD-28), PRM-31 (RD-31), PRM-66 (RD-66), PRM-103 (RD-103), PRM-104 (RD-104), PRM-122 (RD-122), PRM-167 (RD-167)
- Requirement detail RD-8: The jti of a DPoP proof is accepted only once (replays are refused); a jti longer than 200 characters is not tracked.
- Requirement detail RD-28: An access token bound to DPoP cannot be used without a proof from the bound key (cnf.jkt check on the resource server side).
- Requirement detail RD-31: A DPoP proof is accepted only when its signature, embedded key, typ, alg, htm, htu, iat window and ath all match.
- Requirement detail RD-66: userinfo returns only the claims allowed by the token's scope (sub is always returned).
- Requirement detail RD-103: The Store (memory) does not let expired access tokens, interactions or codes be read.
- Requirement detail RD-104: The Store (Firestore) does not let expired access tokens be read.
- Requirement detail RD-122: Even when instances are replaced (an instance stops in the middle of a login and a new one starts), the in-progress login state, sessions, authorization codes and access tokens remain in the store, and the new instance can continue.
- Requirement detail RD-167: The sub in the ID token and userinfo is the account id, not the email address, and it does not change when the passkey is created again.
- Entry 1: API の道 `GET /userinfo`
  - 認証の種類: `access token（Bearer か DPoP）`
  - 条件: token の scope で許した claim だけ返す。DPoP に束縛した token は proof が要る
  - 関係の決まり方: RP の他: token を持てば通る（Bearer は持ち手を確かめない）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1106-1123, src/web/oidc.rs:1181-1183, src/web/mod.rs:1024-1089`
- Entry 2: API の道 `POST /userinfo`
  - 認証の種類: `access token（body の access_token も可）`
  - 条件: GET と同じ
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1186-1195`
