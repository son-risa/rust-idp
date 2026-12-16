# Objects × operations × permissions: アプリの関連づけ（apple-app-site-association）

## A-063 アプリの関連づけ（apple-app-site-association） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-063
- Type: 取得. Operation: (none). Original name: (none). Via: 全体
- Permissions: 匿名 条件つき / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 条件つき / 仕組み 該当しない
- Promises: PRM-135 (RD-135)
- Requirement detail RD-135: In the app association file (apple-app-site-association), only the app that the registration page hands over to is listed in applinks, which open the email links (/r). Apps that only use passkeys are listed in webcredentials only. Each app appears once, and if no app is configured the file answers 404.
- Entry 1: API の道 `GET /.well-known/apple-app-site-association（host の直下）`
  - 認証の種類: `無し`
  - 条件: iOS が読む。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うか、PASSKEY_APPLE_APP_IDS が在るときに返し、どちらも無ければ 404。applinks に載るのは 4 つが揃うときのアプリだけで、PASSKEY_APPLE_APP_IDS のアプリは webcredentials だけに載る。LEGACY_HOSTS でも送り返さない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:400-429`
  - Settings that apply: ST-002 (env:APPLE_APP_ID), ST-003 (env:APP_ANDROID_PACKAGE), ST-004 (env:APP_NAME), ST-005 (env:APP_SCHEME), ST-037 (env:PASSKEY_APPLE_APP_IDS)
