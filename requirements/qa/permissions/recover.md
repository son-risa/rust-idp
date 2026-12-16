# Objects × operations × permissions: 復旧の申し込み（recover）

## A-036 復旧の申し込み（recover） × 復旧のメールを送る
- Page: https://docs.amate.ai/idp/requirements/#op-A-036
- Type: 動作. Operation: 復旧のメールを送る. Original name: recover. Via: 全体
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-004 (passkey を作り直す申し込みの画面), SC-036 (復旧のメール)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-06 (Resend（メールの送り手）)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-014 emailChallenges (sure), D-018 interactions (sure), D-024 sessions (sure)
- Promises: PRM-62 (RD-62), PRM-90 (RD-90), PRM-91 (RD-91), PRM-118 (RD-118), PRM-126 (RD-126), PRM-159 (RD-159), PRM-165 (RD-165)
- Requirement detail RD-62: The page for requesting recovery does not tell who is registered.
- Requirement detail RD-90: Signup and recovery emails are sent only within the per-IP and per-address rate limits.
- Requirement detail RD-91: The sender cannot choose the IP used as the rate limit key.
- Requirement detail RD-118: The rate limits (signup and recovery emails: 30 per hour per IP and 5 per hour per address; DCR: 5 per hour per IP; CIBA requests: 3 per 60 seconds per client and login_hint) are a single limit across all instances that share the same store. Concurrent requests do not get past the limit.
- Requirement detail RD-126: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- Requirement detail RD-159: Rate limit records do not hold email addresses or IP addresses as they are.
- Requirement detail RD-165: When an email link (registration, recovery or invitation) for another account is opened in a browser that is signed in, the user is asked before switching accounts.
- Entry 1: 画面の道 `GET /recover`
  - 認証の種類: `無し（t があればメールの token）`
  - 条件: 復旧の画面を出す。token があれば passkey を作り直す画面
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:95-235`
- Entry 2: API の道 `POST /recover`
  - 認証の種類: `無し`
  - 条件: 回数の上限の内で、登録済みのアドレスに復旧のメールを送る
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:245-294`
