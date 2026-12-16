# Objects × operations × permissions: CIBA の承認の challenge（ciba/passkey-options）

## A-023 CIBA の承認の challenge（ciba/passkey-options） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-023
- Type: 追加. Operation: (none). Original name: (none). Via: 親
- Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 見えない
- Screens: SC-015 (CIBA の要求を承認する画面), SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-010 cibaRequests (sure), D-012 credentials (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-84 (RD-84), PRM-128 (RD-128), PRM-173 (RD-173), PRM-174 (RD-174)
- Requirement detail RD-84: Only the user a CIBA request is addressed to can obtain its challenge or deny it.
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-173: A CIBA approval challenge records when it was issued. A challenge issued at or before the time of signing out of all devices cannot approve the request, even with a valid passkey signature; a challenge with no issue time is treated the same way. A challenge issued after that time can approve.
- Requirement detail RD-174: When the CIBA approval page has no session, when asking for the approval challenge returns 401, or when the approval returns 401 with the body sign-in required, it shows a message asking to sign in again with a link that carries the mark ?next=ciba. After signing in, the user is returned to the approval page. Only the marks admin and ciba are accepted, and no URL is carried.
- Entry 1: API の道 `POST /ciba/{auth_req_id}/passkey-options`
  - 認証の種類: `cookie（sid、自分の origin から）か access token`
  - 条件: 要求の宛先の利用者だけ。名乗りが無ければ 401、cookie で他の origin から来れば 403、宛先が違うか期限切れなら 404
  - 関係の決まり方: 自: 要求の宛先（account）が名乗った人
  - 確かめ方: handler と試験（src/web/ciba.rs:938-1082）を読んだ
  - 根拠: `src/web/ciba.rs:617-676, src/web/ciba.rs:576-613`
