# Objects × operations × permissions: CIBA の要求（ciba/history）

## A-021 CIBA の要求（ciba/history） × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-021
- Type: 一覧. Operation: (none). Original name: 答えた要求の履歴. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-009 cibaHistory (sure), D-010 cibaRequests (sure)
- Promises: PRM-128 (RD-128), PRM-129 (RD-129)
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-129: The list of pending requests (the /ciba page and /ciba/pending) and the history of answered requests (/ciba/history) return only requests addressed to the user who identified themselves.
- Entry 1: API の道 `GET /ciba/history`
  - 認証の種類: `access token`
  - 条件: token の本人宛ての履歴だけ。ついでに期限切れを片づける
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:117-154`
