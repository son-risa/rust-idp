# Objects × operations × permissions: CIBA の要求（ciba）

## A-020 CIBA の要求（ciba） × 一覧
- Page: https://docs.amate.ai/idp/requirements/#op-A-020
- Type: 一覧. Operation: (none). Original name: 待っている要求. Via: 尋ねた人
- Permissions: 匿名 入口で違う / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 入口で違う
- Screens: SC-015 (CIBA の要求を承認する画面), SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-009 cibaHistory (sure), D-010 cibaRequests (sure)
- Promises: PRM-128 (RD-128), PRM-129 (RD-129), PRM-174 (RD-174)
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-129: The list of pending requests (the /ciba page and /ciba/pending) and the history of answered requests (/ciba/history) return only requests addressed to the user who identified themselves.
- Requirement detail RD-174: When the CIBA approval page has no session, when asking for the approval challenge returns 401, or when the approval returns 401 with the body sign-in required, it shows a message asking to sign in again with a link that carries the mark ?next=ciba. After signing in, the user is returned to the approval page. Only the marks admin and ciba are accepted, and no URL is carried.
- Entry 1: 画面の道 `GET /ciba`
  - Permissions: 匿名 条件つき / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `cookie（sid）`
  - 条件: ログインしていなければ、サインインへの案内を出す。自分宛ての待っている要求だけ並べる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:450-558`
- Entry 2: API の道 `GET /ciba/pending`
  - Permissions: 匿名 断 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
  - When refused: 断る
  - 認証の種類: `access token`
  - 条件: token の本人宛ての要求だけ返す。ついでに期限の切れた要求を片づける
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:70-114`

## A-024 CIBA の要求（ciba） × 承認する
- Page: https://docs.amate.ai/idp/requirements/#op-A-024
- Type: 動作. Operation: 承認する. Original name: approve. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-015 (CIBA の要求を承認する画面), SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-009 cibaHistory (sure), D-010 cibaRequests (sure), D-012 credentials (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-20 (RD-20), PRM-36 (RD-36), PRM-37 (RD-37), PRM-85 (RD-85), PRM-124 (RD-124), PRM-150 (RD-150), PRM-173 (RD-173), PRM-174 (RD-174)
- Requirement detail RD-20: A disabled or deleted account cannot obtain tokens from a code, a refresh token or CIBA, and can neither log in nor approve CIBA.
- Requirement detail RD-36: A CIBA approval is bound to a concrete mandate, and only the approved mandate is put in the token.
- Requirement detail RD-37: A challenge for approving a CIBA request is valid only if it was issued for that request.
- Requirement detail RD-85: Approving a CIBA request requires the passkey of the addressed user (another person's passkey does not work).
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Requirement detail RD-150: Approving or rejecting a CIBA request takes effect only while the request is pending. Even when they race, only the first one takes effect, and the answer cannot be changed afterwards.
- Requirement detail RD-173: A CIBA approval challenge records when it was issued. A challenge issued at or before the time of signing out of all devices cannot approve the request, even with a valid passkey signature; a challenge with no issue time is treated the same way. A challenge issued after that time can approve.
- Requirement detail RD-174: When the CIBA approval page has no session, when asking for the approval challenge returns 401, or when the approval returns 401 with the body sign-in required, it shows a message asking to sign in again with a link that carries the mark ?next=ciba. After signing in, the user is returned to the approval page. Only the marks admin and ciba are accepted, and no URL is carried.
- Entry 1: API の道 `POST /ciba/{auth_req_id}/approve`
  - 認証の種類: `passkey（ログインは要らない）`
  - 条件: challenge がこの要求のために出たもので、宛先の利用者の passkey の署名が合い、アカウントが止まっておらず、要求が待ちのとき
  - 関係の決まり方: 他: ほかの人の passkey は宛先と合わない
  - 確かめ方: handler と試験（src/web/ciba.rs:938-976）を読んだ
  - 根拠: `src/web/ciba.rs:678-784`

## A-025 CIBA の要求（ciba） × 拒否する
- Page: https://docs.amate.ai/idp/requirements/#op-A-025
- Type: 動作. Operation: 拒否する. Original name: reject. Via: 直接
- Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 見えない
- Screens: SC-015 (CIBA の要求を承認する画面), SC-039 (試しの RP の profile の画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-009 cibaHistory (sure), D-010 cibaRequests (sure)
- Promises: PRM-84 (RD-84), PRM-128 (RD-128), PRM-150 (RD-150)
- Requirement detail RD-84: Only the user a CIBA request is addressed to can obtain its challenge or deny it.
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-150: Approving or rejecting a CIBA request takes effect only while the request is pending. Even when they race, only the first one takes effect, and the answer cannot be changed afterwards.
- Entry 1: API の道 `POST /ciba/{auth_req_id}/reject`
  - 認証の種類: `cookie（sid、自分の origin から）か access token`
  - 条件: 要求の宛先の利用者だけ。期限切れは 409 で拒否として確定させない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:786-822, src/web/ciba.rs:576-613`
