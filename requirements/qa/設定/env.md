# 設定: env

## ST-001 env:ADDR
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: infra
- 既定: 読み口の行に無し（無ければ PORT、さらに無ければ "8080"）
- 効き方: ローカル実行（K_SERVICE 無し）で待ち受ける port を、値の末尾の :port から決める。
- 効き先: ④土台（確か）
- 読む所: `src/main.rs:126`
- 約束: なし

## ST-002 env:APPLE_APP_ID
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し
- 効き方: AASA の appID（Team ID と bundle id）を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- 効き先: ①入口（確か）。4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- 入口への効き: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404。前→後: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）。根拠: `src/main.rs:198-206; src/web/register.rs:405-428`
- 絞る入口: A-063#1
- 読む所: `src/main.rs:204`
- 約束: なし

## ST-003 env:APP_ANDROID_PACKAGE
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し
- 効き方: Android でアプリを開く intent の package を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- 効き先: ①入口（確か）。4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- 入口への効き: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404。前→後: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）。根拠: `src/main.rs:198-206; src/web/register.rs:405-428`
- 絞る入口: A-063#1
- 読む所: `src/main.rs:203`
- 約束: なし

## ST-004 env:APP_NAME
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し
- 効き方: 登録の画面に出すアプリの名を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- 効き先: ①入口（確か）。4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- 入口への効き: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404。前→後: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）。根拠: `src/main.rs:198-206; src/web/register.rs:405-428`
- 絞る入口: A-063#1
- 読む所: `src/main.rs:201`
- 約束: なし

## ST-005 env:APP_SCHEME
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し
- 効き方: アプリを開く custom scheme を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- 効き先: ①入口（確か）。4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- 入口への効き: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404。前→後: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）。根拠: `src/main.rs:198-206; src/web/register.rs:405-428`
- 絞る入口: A-063#1
- 読む所: `src/main.rs:202`
- 約束: なし

## ST-006 env:BASE_PATH
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（unwrap_or_default）
- 効き方: issuer の path の接頭辞になり、全部の道をこの接頭辞の下に置く（issuer = ORIGIN + BASE_PATH）。
- 効き先: ④土台（確か）
- 絞る入口: A-061#1、A-061#2
- 読む所: `src/main.rs:45; src/gcp.rs:786`
- 約束: なし

## ST-007 env:CIBA_RP_SECRET
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: 管理コマンド migrate-static-clients --apply のとき、在れば Secret Manager の同じ名の値と一致を確かめ、食い違えば止まる（本体の起動では読まない）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:727`
- 約束: なし

## ST-008 env:CONFORMANCE_FAPI_CALLBACK
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: OpenID 認定スイートの公開の callback の URL
- 効き方: FAPI 認定用の静的 client（fapi-1・fapi-2）の redirect_uri を変える。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:258`
- 約束: なし

## ST-009 env:FAPI1_KID
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-1 の公開鍵（EC の kid）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:254`
- 約束: なし

## ST-010 env:FAPI1_X
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-1 の公開鍵（EC の x）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:252`
- 約束: なし

## ST-011 env:FAPI1_Y
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-1 の公開鍵（EC の y）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:253`
- 約束: なし

## ST-012 env:FAPI2_KID
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-2 の公開鍵（EC の kid）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:254`
- 約束: なし

## ST-013 env:FAPI2_X
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-2 の公開鍵（EC の x）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:252`
- 約束: なし

## ST-014 env:FAPI2_Y
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: FAPI 認定スイートの client fapi-2 の公開鍵（EC の y）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:253`
- 約束: なし

## ST-015 env:FIDO_CONFORMANCE_ENABLED
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し（未設定は無効。"1" か "true" のときだけ有効）
- 効き方: FIDO2 Conformance 用の /fido/* の道を載せるかを決める。
- 効き先: ①入口（確か）。"1" か "true" のとき /fido/* の 6 本の道が載り、未設定なら道が無く 404 になる
- 入口への効き: "1" か "true" のとき /fido/* の 6 本の道が載り、未設定なら道が無く 404 になる。前→後: 道が無い（404）→ 道が在る。根拠: `src/web/mod.rs:302; src/web/mod.rs:324; src/web/mod.rs:506; src/web/mod.rs:528; src/fido/mod.rs:149-161`
- 絞る入口: A-064#1、A-064#2、A-065#1、A-065#2、A-066#1、A-066#2
- 読む所: `src/web/mod.rs:302`
- 約束: なし

## ST-016 env:FIDO_ORIGIN
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: "http://{FIDO_RP_ID}"
- 効き方: /fido/* の WebAuthn 検証で期待する clientDataJSON の origin を変える。
- 効き先: ②結果（確か）。FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/* の検証で照らす origin が変わる
- 読む所: `src/fido/mod.rs:73`
- 約束: なし

## ST-017 env:FIDO_RP_ID
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: "localhost"
- 効き方: /fido/* の WebAuthn の RP ID を変える。
- 効き先: ②結果（確か）。FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/* の options に載る RP ID と検証の照合先が変わる
- 読む所: `src/fido/mod.rs:72`
- 約束: なし

## ST-018 env:FIDO_RP_NAME
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: "rust-idp FIDO2"
- 効き方: /fido/* の WebAuthn の RP の表示名を変える。
- 効き先: ②結果（確か）。FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/attestation/options が返す rp.name が変わる
- 読む所: `src/fido/mod.rs:74`
- 約束: なし

## ST-019 env:FIRESTORE_DATABASE_ID
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: "(default)"（空も未設定とみなす。src/firestore.rs:167-169）
- 効き方: つなぐ Firestore の database を変える。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/firestore.rs:273`
- 約束: なし

## ST-020 env:FIRESTORE_EMULATOR_HOST
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: Firestore の宛先を emulator に向け、K_SERVICE が無くても Firestore を使う配線を入れる（KMS・Secret Manager は入れない。Resend は MAIL_FROM も在るときだけ）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:24; src/firestore.rs:280; src/main.rs:97`
- 約束: なし

## ST-021 env:GCLOUD_PROJECT
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 無し（GOOGLE_CLOUD_PROJECT も無ければ、Firestore を使う配線と管理コマンドは止まる。exit 2）
- 効き方: Firestore・Secret Manager・KMS・FCM へ出るときの GCP の project を決める（GOOGLE_CLOUD_PROJECT より先に見る）。K_SERVICE か FIRESTORE_EMULATOR_HOST が在るとき（gcp の feature の binary）と管理コマンドでは、どちらかが要る。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:398`
- 約束: なし

## ST-022 env:GOOGLE_CLOUD_PROJECT
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 無し（GCLOUD_PROJECT も無ければ止まる）
- 効き方: GCLOUD_PROJECT が無いときに、GCP の project を決める。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:398`
- 約束: なし

## ST-023 env:INTROSPECTION_CLIENT_IDS
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（unwrap_or_default。どの client も自分に出た token だけ）
- 効き方: /introspect と /oauth/mandate/consume で、ほかの client に出た access token も引ける・使い切れる client（RS）を、カンマ区切りの client id で名指す。
- 効き先: ①入口（確か）。名指した client だけが、ほかの client に出た token を引ける・使い切れる。名指さない client には active=false・consumed=false を返す
- 入口への効き: 名指した client だけが、ほかの client に出た token を引ける・使い切れる。名指さない client には active=false・consumed=false を返す。前→後: ほかの client に出た token は見えない（active=false・consumed=false）→ 名指した client には見える。根拠: `src/main.rs:57; src/web/oidc.rs:581-590; src/web/oidc.rs:648; src/web/oidc.rs:675`
- 絞る入口: A-010#1、A-011#1
- 読む所: `src/main.rs:57`
- 約束: なし

## ST-024 env:INVITE_CLIENT_IDS
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（unwrap_or_default。どの client も許さない）
- 効き方: 招待（/invites）と凍結（/accounts/disable）を呼べる confidential client を、カンマ区切りの client id で名指す。
- 効き先: ①入口（確か）。名指した confidential client の要求だけが通り、ほかの client と public client は 403 になる
- 入口への効き: 名指した confidential client の要求だけが通り、ほかの client と public client は 403 になる。前→後: どの client も 403 → 名指した confidential client は通る。根拠: `src/main.rs:56; src/web/register.rs:536; src/web/register.rs:599; src/web/register.rs:625`
- 絞る入口: A-039#1、A-041#1
- 読む所: `src/main.rs:56`
- 約束: なし

## ST-025 env:KMS_ES256_KEY
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: ES256 の署名を Cloud KMS の鍵で行う（無いか初期化に失敗すれば Secret Manager の鍵へ落ちる）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:106`
- 約束: PRM-140（RD-140）
- 要件詳細 RD-140: 本番では、ES256・RS256 の署名の鍵のどちらかを KMS からも Secret Manager からも読めなければ（値が鍵として読み込めないときも含む）、その場で作った鍵で動かずに起動を止める

## ST-026 env:KMS_RS256_KEY
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: RS256 の署名を Cloud KMS の鍵で行う（無いか初期化に失敗すれば Secret Manager の鍵へ落ちる）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:111`
- 約束: PRM-140（RD-140）
- 要件詳細 RD-140: 本番では、ES256・RS256 の署名の鍵のどちらかを KMS からも Secret Manager からも読めなければ（値が鍵として読み込めないときも含む）、その場で作った鍵で動かずに起動を止める

## ST-027 env:K_SERVICE
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: infra
- 既定: 読み口の行に無し
- 効き方: Cloud Run で動いていることを示し、構造化 JSON のログ・0.0.0.0:PORT の待ち受け・Firestore と KMS／Secret Manager の鍵と Resend の配線・正規の鍵が無ければ起動しない守りを入れる。
- 効き先: ④土台（確か）
- 読む所: `src/main.rs:16; src/main.rs:80; src/main.rs:115; src/gcp.rs:24; src/gcp.rs:27; src/fido/mod.rs:76`
- 約束: PRM-140（RD-140）
- 要件詳細 RD-140: 本番では、ES256・RS256 の署名の鍵のどちらかを KMS からも Secret Manager からも読めなければ（値が鍵として読み込めないときも含む）、その場で作った鍵で動かずに起動を止める

## ST-028 env:LEGACY_HOSTS
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（unwrap_or_default。転送しない）
- 効き方: Host が名指した古いホストの要求を、AASA を除いて ORIGIN の同じ path へ 308 で送る。
- 効き先: ①入口（確か）。全部の道の手前にかかる門で、Host だけで決まり道を選ばないので、子の行には結ばない（AASA だけは転送しない）
- 読む所: `src/web/mod.rs:312`
- 約束: PRM-138（RD-138）
- 要件詳細 RD-138: LEGACY_HOSTS に載せた古いホストへの要求は、アプリの関連づけ（apple-app-site-association）を除き、ORIGIN の同じ path と query へ 308 で送る（POST の本文も保つ）

## ST-029 env:LOG_PSEUDONYM_KEY
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（unwrap_or_default）
- 効き方: ログに出す sub の擬似化トークンに混ぜる salt を変える。
- 効き先: ②結果（確か）。ログの sub の擬似化トークン（h: の値）が変わる。応答は変わらない
- 読む所: `src/web/mod.rs:835`
- 約束: PRM-67（RD-67）
- 要件詳細 RD-67: 記録に sub を平文で残さない（擬似化する）

## ST-030 env:MAIL_FROM
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し（無ければ Resend を使わず、メールをログに出す）
- 効き方: Resend で送るメールの差出人を決める。RESEND_API_KEY が在って MAIL_FROM が無いときは、Resend を使わずメールをログに出す（リンクはそこから拾える）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:83`
- 約束: なし

## ST-031 env:ORIGIN
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: "http://localhost:8080"（管理コマンドでは既定無しで止まる。src/gcp.rs:785）
- 効き方: issuer の scheme とホストを決め、LEGACY_HOSTS の転送先にもなる。
- 効き先: ④土台（確か）
- 読む所: `src/main.rs:44; src/gcp.rs:785`
- 約束: PRM-138（RD-138）
- 要件詳細 RD-138: LEGACY_HOSTS に載せた古いホストへの要求は、アプリの関連づけ（apple-app-site-association）を除き、ORIGIN の同じ path と query へ 308 で送る（POST の本文も保つ）

## ST-032 env:PORT
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: infra
- 既定: "8080"
- 効き方: Cloud Run では 0.0.0.0 で待ち受ける port、ローカルでは ADDR が無いときの port を決める。
- 効き先: ④土台（確か）
- 読む所: `src/main.rs:117; src/main.rs:129`
- 約束: なし

## ST-033 env:RESEND_API_KEY
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し
- 効き方: 在れば（MAIL_FROM と合わせて）メールを Resend で送り、無ければ送らずログに出す（Firestore の配線が入るときだけ読む）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/gcp.rs:81`
- 約束: なし

## ST-034 env:RUST_LOG
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: infra
- 既定: "info"（src/main.rs:15）
- 効き方: ログの出す深さ（filter）を変える。
- 効き先: ④土台（見込み）
- 読む所: `src/main.rs:15`
- 約束: なし

## ST-036 env:EDGE_PROXY_SECRET
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 読み口の行に無し（未設定か空なら秘密が無いとみなし、x-edge-* を落とすだけで X-Forwarded-For を替えない。src/web/mod.rs:308-311, 655-666）
- 効き方: 前に置いた Worker と分け持つ秘密。要求の x-edge-secret がこの値と定数時間で一致したときだけ、X-Forwarded-For を Worker が渡した x-edge-client-ip に置き換え、速さの制限（登録・回復のメール、DCR の登録）の鍵にする送り手の IP を変える。一致してもしなくても x-edge-* の見出しは落とす（src/web/mod.rs:313, 655-666, 946-960）。
- 効き先: ②結果（確か）。秘密が一致した要求だけ、速さの制限の鍵にする送り手の IP が Worker の渡した IP に変わる。道を開く・閉じるは変えない（速さの制限で数える相手が変わる）
- 読む所: `src/web/mod.rs:308`
- 約束: PRM-91（RD-91）
- 要件詳細 RD-91: 回数の上限の鍵になる IP は、送り手が自分で選べない

## ST-037 env:PASSKEY_APPLE_APP_IDS
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: core
- 既定: 空（client_ids_from_env の unwrap_or_default。webcredentials に足すアプリが無い。src/main.rs:188-195）
- 効き方: カンマ区切りの Apple の appID（Team ID と bundle id）を、AASA（/.well-known/apple-app-site-association）の webcredentials だけに足す（applinks には載せない）。1 つでも在れば、APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃わなくても AASA を 200 で返す（src/web/register.rs:405-428）。形の違う appID が混じれば起動しない（src/main.rs:210-218）。
- 効き先: ①入口（確か）。1 つでも在れば、APP_* の 4 つが揃わなくても AASA を webcredentials だけで 200 で返す。4 つも無く空なら 404
- 入口への効き: 1 つでも在れば、APP_* の 4 つが揃わなくても AASA を webcredentials だけで 200 で返す。形の違う appID が混じれば起動しない。前→後: 404 → 200（APP_* の 4 つが揃わないとき）。根拠: `src/main.rs:62; src/main.rs:210-218; src/web/register.rs:405-418`
- 絞る入口: A-063#1
- 読む所: `src/main.rs:62`
- 約束: なし

## ST-038 env:SQLITE_PATH
- 置き場: 環境。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（env を直して立て直す）。種類: connect
- 既定: 読み口の行に無し（無ければ保存先をメモリに置き、process を止めると消える。src/main.rs:159, 163-171）
- 効き方: gcp の feature 無しで build した binary で、利用者・passkey・セッションとトークン・CIBA の保存先をこの SQLite の file にする（src/main.rs:100-112, 150-179）。開けなければ起動しない。sqlite の feature 無しの binary では、在ると起動しない（src/main.rs:181-185）。gcp の feature の binary では警告を出すだけで使わない（src/main.rs:93-95）。
- 効き先: ③つなぎ先（確か）
- 読む所: `src/main.rs:103; src/main.rs:93`
- 約束: PRM-146（RD-146）
- 要件詳細 RD-146: gcp の feature 無しの binary で SQLITE_PATH を置いたとき、その file を開けないか、sqlite の feature 無しで build した binary なら、メモリの保存先で動かずに起動を止める
