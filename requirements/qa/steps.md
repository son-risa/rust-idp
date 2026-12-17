# Steps (to make something possible, who does what, in order)

## T-00 rust-idp を本番へ入れる
- Page: https://docs.amate.ai/idp/requirements/#tj-T-00
- Checked: 無し（本番では通していない）
- Source: 2026-11-25 に 8f3fe0f のコードを読んで組んだ
- T-00-1 (外部の準備, 運用者, Google Cloud・Resend): GCP の project に Firestore・KMS の署名鍵（ES256・RS256）・Secret Manager を用意する。メールを送るなら Resend の API 鍵を取る (X-01, X-02, X-03, X-06)
- T-00-2 (配備の設定, 運用者, Google Cloud): Cloud Run に配備し、issuer を決める ORIGIN・BASE_PATH と、つなぎ先の GCLOUD_PROJECT（必須）・KMS_ES256_KEY・KMS_RS256_KEY・RESEND_API_KEY・MAIL_FROM と、passkey の RP を決める FIDO_RP_ID・FIDO_ORIGIN・FIDO_RP_NAME（無ければ localhost の値になり、本番の domain の passkey が作れない）を env に置く。メールのリンクを端末のアプリで受けるなら APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID も置く（README の env の表） (ST-031, ST-006, ST-021, ST-025, ST-026, ST-033, ST-030, ST-002, ST-003, ST-004, ST-005, ST-035, ST-017, ST-016, ST-018, X-09)

## T-01 RP（client）を登録する
- Page: https://docs.amate.ai/idp/requirements/#tj-T-01
- Checked: 無し（本番では通していない）
- Source: 2026-11-25 に 8f3fe0f のコードを読んで組んだ
- Needed first: T-00, T-04
- T-01-1 (物×処理, 管理者): 管理画面の IAT の画面で、profile・期限・使い回しを選んで IAT を発行する (A-057, SC-022, XO-029, XO-033, D-013, D-005)
- T-01-2 (物×処理, 管理者): 続けて開く一度だけ見せる画面で、生の IAT を写す（見られるのは発行した管理者だけ） (A-059, SC-023, XO-034, D-005)
- T-01-3 (物×処理, 匿名): RP の作り手が、受け取った IAT を Bearer に付けて /oauth/register を呼び、client を作る（IAT の制約の内に限る） (A-012, X-03, XO-030, XO-025, D-013, D-011)
- T-01-4 (配備の設定, 運用者): RP と別の client の RS が、RP に出た access token を /introspect で引き、mandate を /oauth/mandate/consume で使い切るなら、RS の client id を INTROSPECTION_CLIENT_IDS に載せて配備し直す（載せなければ自分に出た token しか引けない） (ST-023)

## T-02 利用者を招待して登録させる
- Page: https://docs.amate.ai/idp/requirements/#tj-T-02
- Checked: 無し（本番では通していない）
- Source: 2026-11-25 に 8f3fe0f のコードを読んで組んだ
- Needed first: T-01
- T-02-1 (配備の設定, 運用者): 招待を許す confidential な client の id を INVITE_CLIENT_IDS に載せて配備し直す (ST-024)
- T-02-2 (物×処理, RP): RP が client 認証を付けて /invites に宛先のメールアドレスを送り、登録のリンクを受け取って利用者に渡す (A-039, XO-046, D-014)
- T-02-3 (物×処理, 匿名): 利用者がリンクを開き、名前を入れて passkey を作る。終わると RP の return_to へ戻る (A-040, A-028, A-029, SC-006, XO-047, XO-044, XO-036, XO-040, XO-048, XO-050, D-014, D-025, D-003, D-012, D-021)

## T-03 passkey を失った利用者が復旧する
- Page: https://docs.amate.ai/idp/requirements/#tj-T-03
- Checked: 無し（本番では通していない）
- Source: 2026-11-25 に 8f3fe0f のコードを読んで組んだ
- Needed first: T-00
- T-03-1 (物×処理, 利用者): サインインの画面の「passkey が使えない」から、登録したメールアドレスを送る (A-036, SC-004, X-06, XO-046, XO-070, D-014)
- T-03-2 (物×処理, 利用者): 届いた復旧のメールのリンクを、使いたい端末で 15 分の内に開き、新しい passkey を作る。ほかのセッションと token は失効し（前の passkey は残る）、知らせのメールが届く (A-037, A-038, SC-036, SC-007, SC-037, X-06, XO-047, XO-040, XO-071, D-014, D-012, D-024)

## T-04 管理者を足す
- Page: https://docs.amate.ai/idp/requirements/#tj-T-04
- Checked: 無し（本番では通していない）
- Source: 2026-11-25 に 8f3fe0f のコードを読んで組んだ
- Needed first: T-00
- T-04-1 (配備の設定, 運用者): 最初の管理者は、運用者が運用の道具（CLI）の grant-admin で、登録済みのアカウントを名指して作る（src/gcp.rs:535） (X-03, XO-052)
- T-04-2 (物×処理, 管理者): 管理画面の利用者の詳しい画面で「管理者にする」を押す (A-045, SC-017, SC-018, XO-052, D-006)
