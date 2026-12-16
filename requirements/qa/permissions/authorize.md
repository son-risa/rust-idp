# Objects × operations × permissions: 認可の要求（authorize）

## A-003 認可の要求（authorize） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-003
- Type: 追加. Operation: (none). Original name: authorize. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-040 (サインイン)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-008 authCodes (sure), D-011 clients (sure), D-018 interactions (sure), D-020 parRequests (sure), D-024 sessions (sure), D-026 static_clients (likely)
- Promises: PRM-27 (RD-27), PRM-46 (RD-46), PRM-59 (RD-59), PRM-95 (RD-95), PRM-113 (RD-113), PRM-114 (RD-114), PRM-115 (RD-115), PRM-116 (RD-116), PRM-117 (RD-117), PRM-122 (RD-122), PRM-124 (RD-124), PRM-127 (RD-127), PRM-134 (RD-134), PRM-151 (RD-151), PRM-162 (RD-162)
- Requirement detail RD-27: Only S256 is accepted as the PKCE code_challenge_method (an omitted method is treated as plain and refused). Public clients must use PKCE.
- Requirement detail RD-46: The redirect_uri at authorize is accepted only when it is byte-for-byte identical to a registered value (no normalisation or prefix matching). If it does not match, nothing is returned to the RP.
- Requirement detail RD-59: The response_type at authorize is code only, and scope must contain openid.
- Requirement detail RD-95: Whether to use the session or ask again follows the rules for prompt=none, max_age and prompt=login.
- Requirement detail RD-113: Values placed in a response reach the RP unchanged even when they contain delimiter characters or non-ASCII characters. No value under another name is created.
- Requirement detail RD-114: The query that a redirect_uri already has is kept when delivering.
- Requirement detail RD-115: The destination is only the redirect_uri that was passed. The port, the path and a trailing `/` are not changed either.
- Requirement detail RD-116: The validation returns the same answer for the same request, however many times and in whatever order it is run.
- Requirement detail RD-117: When the validation refuses, it uses only errors that can be returned to the RP in an authorization response (not invalid_client and the like).
- Requirement detail RD-122: Even when instances are replaced (an instance stops in the middle of a login and a new one starts), the in-progress login state, sessions, authorization codes and access tokens remain in the store, and the new instance can continue.
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Requirement detail RD-127: The ciba:approve scope can be requested only by a client whose registered scope lists ciba:approve. Another client that asks for it at /authorize (including through PAR) or in a CIBA request is refused with invalid_scope, and a refresh cannot add ciba:approve when the original grant lacked it (the refused refresh does not use up the refresh token). Clients registered through DCR do not get it.
- Requirement detail RD-134: For a client registered to require pushed authorization requests, /authorize refuses a request that does not come through a request_uri with invalid_request and issues no code. A request that comes through a request_uri proceeds with the pushed values only; values placed on the front channel, such as scope or code_challenge, do not override them.
- Requirement detail RD-151: A client_id that is not registered is refused even with the none client authentication method (with invalid_client at both authorize and the token endpoint).
- Requirement detail RD-162: When a sign-in has expired, the page sends the user back, with iss added, only to the login entry (initiate_login_uri) registered by the client named in the request. It does not send the user back for a client without an entry or for an unknown client.
- Entry 1: API の道 `GET /authorize`
  - 認証の種類: `無し（sid の cookie があれば SSO に使う）`
  - 条件: client_id が解決でき redirect_uri が登録と一致するとき（合わなければ RP へ返さず画面に誤りを出す）。require_par の client は PAR の request_uri が要る。PAR の request_uri は作った client だけが使える。sid のセッションが prompt・max_age を満たせば、ログインの画面を出さずに code を出す
  - 関係の決まり方: 自: sid のセッションの本人として code を受ける。他: ほかの client が預けた request_uri を使う
  - 確かめ方: handler を読んだ。RP の列は、この道をブラウザが呼ぶので該当しないとした（RP の条件は条件の文に書いた）
  - 根拠: `src/web/oidc.rs:93-284, src/web/oidc.rs:156-164, src/web/oidc.rs:206-212, src/web/oidc.rs:240-251`

## A-004 認可の要求（authorize） × 再開する
- Page: https://docs.amate.ai/idp/requirements/#op-A-004
- Type: 動作. Operation: 再開する. Original name: authorize/resume. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-008 authCodes (sure), D-011 clients (sure), D-018 interactions (sure), D-020 parRequests (sure), D-026 static_clients (likely)
- Promises: PRM-10 (RD-10), PRM-38 (RD-38), PRM-108 (RD-108), PRM-122 (RD-122), PRM-126 (RD-126)
- Requirement detail RD-10: A login interaction can be used for /authorize/resume only once (only one even when concurrent).
- Requirement detail RD-38: A login can be completed or cancelled only in the browser that started it (the interaction marker cookie).
- Requirement detail RD-108: When the store cannot answer, it fails closed (rotation, interactions and nonce consumption do not go through; the response is a 5xx).
- Requirement detail RD-122: Even when instances are replaced (an instance stops in the middle of a login and a new one starts), the in-progress login state, sessions, authorization codes and access tokens remain in the store, and the new instance can continue.
- Requirement detail RD-126: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- Entry 1: API の道 `GET /authorize/resume`
  - 認証の種類: `cookie（印 __Host-ix_{uid}）`
  - 条件: ログインを始めたブラウザの印があり、ログインを済ませた interaction のときだけ。interaction は 1 度だけ使える
  - 関係の決まり方: 他: ほかのブラウザが始めた interaction
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:286-352, src/web/mod.rs:79-91`

## A-005 認可の要求（authorize） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-005
- Type: 取得. Operation: (none). Original name: ログインの画面. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-001 (passkey でサインインする画面), SC-002 (別のブラウザで始めたサインインの案内)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure), D-018 interactions (sure), D-026 static_clients (likely)
- Promises: PRM-38 (RD-38), PRM-162 (RD-162)
- Requirement detail RD-38: A login can be completed or cancelled only in the browser that started it (the interaction marker cookie).
- Requirement detail RD-162: When a sign-in has expired, the page sends the user back, with iss added, only to the login entry (initiate_login_uri) registered by the client named in the request. It does not send the user back for a client without an entry or for an unknown client.
- Entry 1: 画面の道 `GET /login/{uid}`
  - 認証の種類: `cookie（印）`
  - 条件: 始めたブラウザだけにログインの画面を出す。interaction が切れていれば、その client の initiate_login_uri へ送り直す
  - 関係の決まり方: 他: ほかのブラウザ（印が合わない）。ほかのブラウザには画面を出さず、client の入口へ誘う
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/login.rs:18-145`

## A-006 認可の要求（authorize） × 取り消す
- Page: https://docs.amate.ai/idp/requirements/#op-A-006
- Type: 動作. Operation: 取り消す. Original name: login/cancel. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 断 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 断 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-010 (取り消す)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-011 clients (sure), D-018 interactions (sure), D-026 static_clients (likely)
- Promises: PRM-38 (RD-38)
- Requirement detail RD-38: A login can be completed or cancelled only in the browser that started it (the interaction marker cookie).
- Entry 1: 画面の道 `GET /login/{uid}/cancel`
  - 認証の種類: `cookie（印）`
  - 条件: 始めたブラウザだけが取り消せる。登録済みの redirect_uri へ access_denied を返す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:356-404`
