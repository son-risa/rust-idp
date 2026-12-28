# Settings: env

## ST-001 env:ADDR
- Page: https://docs.amate.ai/idp/requirements/#st-ST-001
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: infra
- Default: 読み口の行に無し（無ければ PORT、さらに無ければ "8080"）
- Effect: ローカル実行（K_SERVICE 無し）で待ち受ける port を、値の末尾の :port から決める。
- Applies to: ④土台 (確か)
- Read at: `src/main.rs:126`
- Promises: none

## ST-002 env:APPLE_APP_ID
- Page: https://docs.amate.ai/idp/requirements/#st-ST-002
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し
- Effect: AASA の appID（Team ID と bundle id）を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- Applies to: ①入口 (確か). 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- Effect on entries: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404. Before -> after: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）. Source: `src/main.rs:198-206; src/web/register.rs:405-428`
- Entries it narrows: A-063#1
- Read at: `src/main.rs:204`
- Promises: none

## ST-003 env:APP_ANDROID_PACKAGE
- Page: https://docs.amate.ai/idp/requirements/#st-ST-003
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し
- Effect: Android でアプリを開く intent の package を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- Applies to: ①入口 (確か). 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- Effect on entries: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404. Before -> after: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）. Source: `src/main.rs:198-206; src/web/register.rs:405-428`
- Entries it narrows: A-063#1
- Read at: `src/main.rs:203`
- Promises: none

## ST-004 env:APP_NAME
- Page: https://docs.amate.ai/idp/requirements/#st-ST-004
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し
- Effect: 登録の画面に出すアプリの名を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- Applies to: ①入口 (確か). 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- Effect on entries: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404. Before -> after: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）. Source: `src/main.rs:198-206; src/web/register.rs:405-428`
- Entries it narrows: A-063#1
- Read at: `src/main.rs:201`
- Promises: none

## ST-005 env:APP_SCHEME
- Page: https://docs.amate.ai/idp/requirements/#st-ST-005
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し
- Effect: アプリを開く custom scheme を決める。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うときだけ、登録の passkey を作る画面にアプリで開く誘導を出し、AASA（/.well-known/apple-app-site-association）の applinks と webcredentials にそのアプリを載せる。揃わなければモバイルでも Web で登録し、applinks にはアプリを載せない（PASSKEY_APPLE_APP_IDS も空なら AASA は 404）。
- Applies to: ①入口 (確か). 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404
- Effect on entries: 4 つが揃うときだけ AASA の applinks にアプリを載せる。揃わなければ applinks にアプリを載せず、PASSKEY_APPLE_APP_IDS も空なら 404. Before -> after: applinks 無し（PASSKEY_APPLE_APP_IDS も空なら 404）→ applinks に載る（200）. Source: `src/main.rs:198-206; src/web/register.rs:405-428`
- Entries it narrows: A-063#1
- Read at: `src/main.rs:202`
- Promises: none

## ST-006 env:BASE_PATH
- Page: https://docs.amate.ai/idp/requirements/#st-ST-006
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（unwrap_or_default）
- Effect: issuer の path の接頭辞になり、全部の道をこの接頭辞の下に置く（issuer = ORIGIN + BASE_PATH）。
- Applies to: ④土台 (確か)
- Entries it narrows: A-061#1, A-061#2
- Read at: `src/main.rs:45; src/gcp.rs:810`
- Promises: none

## ST-007 env:CIBA_RP_SECRET
- Page: https://docs.amate.ai/idp/requirements/#st-ST-007
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: 管理コマンド migrate-static-clients --apply のとき、在れば Secret Manager の同じ名の値と一致を確かめ、食い違えば止まる（本体の起動では読まない）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:751`
- Promises: none

## ST-008 env:CONFORMANCE_FAPI_CALLBACK
- Page: https://docs.amate.ai/idp/requirements/#st-ST-008
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: OpenID 認定スイートの公開の callback の URL
- Effect: FAPI 認定用の静的 client（fapi-1・fapi-2）の redirect_uri を変える。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:258`
- Promises: none

## ST-009 env:FAPI1_KID
- Page: https://docs.amate.ai/idp/requirements/#st-ST-009
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-1 の公開鍵（EC の kid）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:254`
- Promises: none

## ST-010 env:FAPI1_X
- Page: https://docs.amate.ai/idp/requirements/#st-ST-010
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-1 の公開鍵（EC の x）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:252`
- Promises: none

## ST-011 env:FAPI1_Y
- Page: https://docs.amate.ai/idp/requirements/#st-ST-011
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-1 の公開鍵（EC の y）を与える。FAPI1_X・FAPI1_Y・FAPI1_KID の 3 つが揃うときだけ fapi-1 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:253`
- Promises: none

## ST-012 env:FAPI2_KID
- Page: https://docs.amate.ai/idp/requirements/#st-ST-012
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-2 の公開鍵（EC の kid）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:254`
- Promises: none

## ST-013 env:FAPI2_X
- Page: https://docs.amate.ai/idp/requirements/#st-ST-013
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-2 の公開鍵（EC の x）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:252`
- Promises: none

## ST-014 env:FAPI2_Y
- Page: https://docs.amate.ai/idp/requirements/#st-ST-014
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: FAPI 認定スイートの client fapi-2 の公開鍵（EC の y）を与える。FAPI2_X・FAPI2_Y・FAPI2_KID の 3 つが揃うときだけ fapi-2 を静的に登録する。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:253`
- Promises: none

## ST-015 env:FIDO_CONFORMANCE_ENABLED
- Page: https://docs.amate.ai/idp/requirements/#st-ST-015
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し（未設定は無効。"1" か "true" のときだけ有効）
- Effect: FIDO2 Conformance 用の /fido/* の道を載せるかを決める。
- Applies to: ①入口 (確か). "1" か "true" のとき /fido/* の 6 本の道が載り、未設定なら道が無く 404 になる
- Effect on entries: "1" か "true" のとき /fido/* の 6 本の道が載り、未設定なら道が無く 404 になる. Before -> after: 道が無い（404）→ 道が在る. Source: `src/web/mod.rs:302; src/web/mod.rs:324; src/web/mod.rs:506; src/web/mod.rs:528; src/fido/mod.rs:149-161`
- Entries it narrows: A-064#1, A-064#2, A-065#1, A-065#2, A-066#1, A-066#2
- Read at: `src/web/mod.rs:302`
- Promises: none

## ST-016 env:FIDO_ORIGIN
- Page: https://docs.amate.ai/idp/requirements/#st-ST-016
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: "http://{FIDO_RP_ID}"
- Effect: /fido/* の WebAuthn 検証で期待する clientDataJSON の origin を変える。
- Applies to: ②結果 (確か). FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/* の検証で照らす origin が変わる
- Read at: `src/fido/mod.rs:73`
- Promises: none

## ST-017 env:FIDO_RP_ID
- Page: https://docs.amate.ai/idp/requirements/#st-ST-017
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: "localhost"
- Effect: /fido/* の WebAuthn の RP ID を変える。
- Applies to: ②結果 (確か). FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/* の options に載る RP ID と検証の照合先が変わる
- Read at: `src/fido/mod.rs:72`
- Promises: none

## ST-018 env:FIDO_RP_NAME
- Page: https://docs.amate.ai/idp/requirements/#st-ST-018
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: "rust-idp FIDO2"
- Effect: /fido/* の WebAuthn の RP の表示名を変える。
- Applies to: ②結果 (確か). FIDO_CONFORMANCE_ENABLED が有効なときだけ、/fido/attestation/options が返す rp.name が変わる
- Read at: `src/fido/mod.rs:74`
- Promises: none

## ST-019 env:FIRESTORE_DATABASE_ID
- Page: https://docs.amate.ai/idp/requirements/#st-ST-019
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: "(default)"（空も未設定とみなす。src/firestore.rs:167-169）
- Effect: つなぐ Firestore の database を変える。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/firestore.rs:273`
- Promises: none

## ST-020 env:FIRESTORE_EMULATOR_HOST
- Page: https://docs.amate.ai/idp/requirements/#st-ST-020
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: Firestore の宛先を emulator に向け、K_SERVICE が無くても Firestore を使う配線を入れる（KMS・Secret Manager は入れない。Resend は MAIL_FROM も在るときだけ）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:61; src/firestore.rs:280; src/main.rs:97`
- Promises: none

## ST-021 env:GCLOUD_PROJECT
- Page: https://docs.amate.ai/idp/requirements/#st-ST-021
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 無し（GOOGLE_CLOUD_PROJECT も無ければ、Firestore を使う配線と管理コマンドは止まる。exit 2）
- Effect: Firestore・Secret Manager・KMS・FCM へ出るときの GCP の project を決める（GOOGLE_CLOUD_PROJECT より先に見る）。K_SERVICE か FIRESTORE_EMULATOR_HOST が在るとき（gcp の feature の binary）と管理コマンドでは、どちらかが要る。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:422`
- Promises: none

## ST-022 env:GOOGLE_CLOUD_PROJECT
- Page: https://docs.amate.ai/idp/requirements/#st-ST-022
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 無し（GCLOUD_PROJECT も無ければ止まる）
- Effect: GCLOUD_PROJECT が無いときに、GCP の project を決める。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:422`
- Promises: none

## ST-023 env:INTROSPECTION_CLIENT_IDS
- Page: https://docs.amate.ai/idp/requirements/#st-ST-023
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（unwrap_or_default。どの client も自分に出た token だけ）
- Effect: /introspect と /oauth/mandate/consume で、ほかの client に出た access token も引ける・使い切れる client（RS）を、カンマ区切りの client id で名指す。
- Applies to: ①入口 (確か). 名指した client だけが、ほかの client に出た token を引ける・使い切れる。名指さない client には active=false・consumed=false を返す
- Effect on entries: 名指した client だけが、ほかの client に出た token を引ける・使い切れる。名指さない client には active=false・consumed=false を返す. Before -> after: ほかの client に出た token は見えない（active=false・consumed=false）→ 名指した client には見える. Source: `src/main.rs:57; src/web/oidc.rs:581-590; src/web/oidc.rs:648; src/web/oidc.rs:675`
- Entries it narrows: A-010#1, A-011#1
- Read at: `src/main.rs:57`
- Promises: none

## ST-024 env:INVITE_CLIENT_IDS
- Page: https://docs.amate.ai/idp/requirements/#st-ST-024
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（unwrap_or_default。どの client も許さない）
- Effect: 招待（/invites）と凍結（/accounts/disable）を呼べる confidential client を、カンマ区切りの client id で名指す。
- Applies to: ①入口 (確か). 名指した confidential client の要求だけが通り、ほかの client と public client は 403 になる
- Effect on entries: 名指した confidential client の要求だけが通り、ほかの client と public client は 403 になる. Before -> after: どの client も 403 → 名指した confidential client は通る. Source: `src/main.rs:56; src/web/register.rs:536; src/web/register.rs:599; src/web/register.rs:625`
- Entries it narrows: A-039#1, A-041#1
- Read at: `src/main.rs:56`
- Promises: none

## ST-025 env:KMS_ES256_KEY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-025
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: ES256 の署名を Cloud KMS の鍵で行う（無いか初期化に失敗すれば Secret Manager の鍵へ落ちる）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:130`
- Promises: PRM-140 (RD-140)
- Requirement detail RD-140: In production, if either the ES256 or the RS256 signing key can be read from neither KMS nor Secret Manager (including when the value cannot be loaded as a key), the server stops at startup instead of running with a key generated on the spot.

## ST-026 env:KMS_RS256_KEY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-026
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: RS256 の署名を Cloud KMS の鍵で行う（無いか初期化に失敗すれば Secret Manager の鍵へ落ちる）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:135`
- Promises: PRM-140 (RD-140)
- Requirement detail RD-140: In production, if either the ES256 or the RS256 signing key can be read from neither KMS nor Secret Manager (including when the value cannot be loaded as a key), the server stops at startup instead of running with a key generated on the spot.

## ST-027 env:K_SERVICE
- Page: https://docs.amate.ai/idp/requirements/#st-ST-027
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: infra
- Default: 読み口の行に無し
- Effect: Cloud Run で動いていることを示し、構造化 JSON のログ・0.0.0.0:PORT の待ち受け・Firestore と KMS／Secret Manager の鍵と Resend の配線・正規の鍵が無ければ起動しない守りを入れる。
- Applies to: ④土台 (確か)
- Read at: `src/main.rs:16; src/main.rs:80; src/main.rs:115; src/gcp.rs:61; src/gcp.rs:64; src/fido/mod.rs:76`
- Promises: PRM-140 (RD-140)
- Requirement detail RD-140: In production, if either the ES256 or the RS256 signing key can be read from neither KMS nor Secret Manager (including when the value cannot be loaded as a key), the server stops at startup instead of running with a key generated on the spot.

## ST-028 env:LEGACY_HOSTS
- Page: https://docs.amate.ai/idp/requirements/#st-ST-028
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（unwrap_or_default。転送しない）
- Effect: Host が名指した古いホストの要求を、AASA を除いて ORIGIN の同じ path へ 308 で送る。
- Applies to: ①入口 (確か). 全部の道の手前にかかる門で、Host だけで決まり道を選ばないので、子の行には結ばない（AASA だけは転送しない）
- Read at: `src/web/mod.rs:312`
- Promises: PRM-138 (RD-138)
- Requirement detail RD-138: A request to an old host listed in LEGACY_HOSTS is redirected with 308 to the same path and query on ORIGIN, so a POST keeps its body. The app association file (apple-app-site-association) is the only exception.

## ST-029 env:LOG_PSEUDONYM_KEY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-029
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（unwrap_or_default）
- Effect: ログに出す sub の擬似化トークンに混ぜる salt を変える。
- Applies to: ②結果 (確か). ログの sub の擬似化トークン（h: の値）が変わる。応答は変わらない
- Read at: `src/web/mod.rs:835`
- Promises: PRM-67 (RD-67)
- Requirement detail RD-67: sub is not written to logs in plain text (it is pseudonymised).

## ST-030 env:MAIL_FROM
- Page: https://docs.amate.ai/idp/requirements/#st-ST-030
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し（無ければ Resend を使わず、メールをログに出す）
- Effect: Resend で送るメールの差出人を決める。RESEND_API_KEY が在って MAIL_FROM が無いときは、Resend を使わずメールをログに出す（リンクはそこから拾える）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:107`
- Promises: none

## ST-031 env:ORIGIN
- Page: https://docs.amate.ai/idp/requirements/#st-ST-031
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: "http://localhost:8080"（管理コマンドでは既定無しで止まる。src/gcp.rs:809）
- Effect: issuer の scheme とホストを決め、LEGACY_HOSTS の転送先にもなる。
- Applies to: ④土台 (確か)
- Read at: `src/main.rs:44; src/gcp.rs:809`
- Promises: PRM-138 (RD-138)
- Requirement detail RD-138: A request to an old host listed in LEGACY_HOSTS is redirected with 308 to the same path and query on ORIGIN, so a POST keeps its body. The app association file (apple-app-site-association) is the only exception.

## ST-032 env:PORT
- Page: https://docs.amate.ai/idp/requirements/#st-ST-032
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: infra
- Default: "8080"
- Effect: Cloud Run では 0.0.0.0 で待ち受ける port、ローカルでは ADDR が無いときの port を決める。
- Applies to: ④土台 (確か)
- Read at: `src/main.rs:117; src/main.rs:129`
- Promises: none

## ST-033 env:RESEND_API_KEY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-033
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し
- Effect: 在れば（MAIL_FROM と合わせて）メールを Resend で送り、無ければ送らずログに出す（Firestore の配線が入るときだけ読む）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:105`
- Promises: none

## ST-034 env:RUST_LOG
- Page: https://docs.amate.ai/idp/requirements/#st-ST-034
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: infra
- Default: "info"（src/main.rs:15）
- Effect: ログの出す深さ（filter）を変える。
- Applies to: ④土台 (見込み)
- Read at: `src/main.rs:15`
- Promises: none

## ST-036 env:EDGE_PROXY_SECRET
- Page: https://docs.amate.ai/idp/requirements/#st-ST-036
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 読み口の行に無し（未設定か空なら秘密が無いとみなし、x-edge-* を落とすだけで X-Forwarded-For を替えない。src/web/mod.rs:308-311, 655-666）
- Effect: 前に置いた Worker と分け持つ秘密。要求の x-edge-secret がこの値と定数時間で一致したときだけ、X-Forwarded-For を Worker が渡した x-edge-client-ip に置き換え、速さの制限（登録・回復のメール、DCR の登録）の鍵にする送り手の IP を変える。一致してもしなくても x-edge-* の見出しは落とす（src/web/mod.rs:313, 655-666, 946-960）。
- Applies to: ②結果 (確か). 秘密が一致した要求だけ、速さの制限の鍵にする送り手の IP が Worker の渡した IP に変わる。道を開く・閉じるは変えない（速さの制限で数える相手が変わる）
- Read at: `src/web/mod.rs:308`
- Promises: PRM-91 (RD-91)
- Requirement detail RD-91: The sender cannot choose the IP used as the rate limit key.

## ST-037 env:PASSKEY_APPLE_APP_IDS
- Page: https://docs.amate.ai/idp/requirements/#st-ST-037
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: core
- Default: 空（client_ids_from_env の unwrap_or_default。webcredentials に足すアプリが無い。src/main.rs:188-195）
- Effect: カンマ区切りの Apple の appID（Team ID と bundle id）を、AASA（/.well-known/apple-app-site-association）の webcredentials だけに足す（applinks には載せない）。1 つでも在れば、APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃わなくても AASA を 200 で返す（src/web/register.rs:405-428）。形の違う appID が混じれば起動しない（src/main.rs:210-218）。
- Applies to: ①入口 (確か). 1 つでも在れば、APP_* の 4 つが揃わなくても AASA を webcredentials だけで 200 で返す。4 つも無く空なら 404
- Effect on entries: 1 つでも在れば、APP_* の 4 つが揃わなくても AASA を webcredentials だけで 200 で返す。形の違う appID が混じれば起動しない. Before -> after: 404 → 200（APP_* の 4 つが揃わないとき）. Source: `src/main.rs:62; src/main.rs:210-218; src/web/register.rs:405-418`
- Entries it narrows: A-063#1
- Read at: `src/main.rs:62`
- Promises: none

## ST-038 env:SQLITE_PATH
- Page: https://docs.amate.ai/idp/requirements/#st-ST-038
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し（無ければ保存先をメモリに置き、process を止めると消える。src/main.rs:159, 163-171）
- Effect: gcp の feature 無しで build した binary で、利用者・passkey・セッションとトークン・CIBA の保存先をこの SQLite の file にする（src/main.rs:100-112, 150-179）。開けなければ起動しない。sqlite の feature 無しの binary では、在ると起動しない（src/main.rs:181-185）。gcp の feature の binary では警告を出すだけで使わない（src/main.rs:93-95）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/main.rs:103; src/main.rs:93`
- Promises: PRM-146 (RD-146)
- Requirement detail RD-146: In a binary built without the gcp feature, if SQLITE_PATH is set but the file cannot be opened, or the binary was built without the sqlite feature, the server stops at startup instead of running with its storage in memory.

## ST-039 env:KMS_ES256_VERIFY_ONLY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-039
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し（無ければ、確かめにだけ載せる版は無い）
- Effect: 署名には使わず、/jwks と id_token_hint の確かめにだけ載せる ES256 の鍵の版（カンマ区切りの cryptoKeyVersion の道）。鍵の入れ替えの前後に使う。本番（K_SERVICE が在る）だけで読み、読めなかった版は記録して飛ばし、起動は続ける（src/gcp.rs:13-48、docs/operations.md）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:28`
- Promises: PRM-175 (RD-175)
- Requirement detail RD-175: At startup in production, each key version listed in KMS_ES256_VERIFY_ONLY or KMS_RS256_VERIFY_ONLY (comma-separated cryptoKeyVersion paths; surrounding spaces and empty items are ignored) is published in /jwks and used to verify ID Tokens, but never to sign. Versions in the RS256 variable are read as RS256 keys and versions in the ES256 variable as ES256 keys. A version that cannot be read is logged as kms_verify_only_key_skipped and skipped; the other versions are still published and startup continues.

## ST-040 env:KMS_RS256_VERIFY_ONLY
- Page: https://docs.amate.ai/idp/requirements/#st-ST-040
- Stored in: 環境. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（env を直して立て直す）. Kind: connect
- Default: 読み口の行に無し（無ければ、確かめにだけ載せる版は無い）
- Effect: ST-039 の RS256 の鍵の版。働きは ST-039 と同じ（src/gcp.rs:13-48、docs/operations.md）。
- Applies to: ③つなぎ先 (確か)
- Read at: `src/gcp.rs:29`
- Promises: PRM-175 (RD-175)
- Requirement detail RD-175: At startup in production, each key version listed in KMS_ES256_VERIFY_ONLY or KMS_RS256_VERIFY_ONLY (comma-separated cryptoKeyVersion paths; surrounding spaces and empty items are ignored) is published in /jwks and used to verify ID Tokens, but never to sign. Versions in the RS256 variable are read as RS256 keys and versions in the ES256 variable as ES256 keys. A version that cannot be read is logged as kms_verify_only_key_skipped and skipped; the other versions are still published and startup continues.
