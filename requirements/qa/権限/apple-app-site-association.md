# 物×処理×権限: アプリの関連づけ（apple-app-site-association）

## A-063 アプリの関連づけ（apple-app-site-association） × 取得
- 型: 取得。処理: （無し）。元の名: （無し）。経由: 全体
- 権限: 匿名 条件つき／利用者（自分の物） 該当しない／利用者（自分のでない物） 条件つき／管理者（自分の物） 該当しない／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 条件つき／仕組み 該当しない
- 約束: PRM-135（RD-135）
- 要件詳細 RD-135: アプリの関連づけ（apple-app-site-association）で、メールのリンク（/r）を開く applinks に載るのは、登録の画面が渡すアプリだけ。passkey を使うだけのアプリは webcredentials にだけ載る。同じアプリは 1 度だけ載り、アプリが 1 つも設定されていなければ 404 を返す
- 入口 1: API の道 `GET /.well-known/apple-app-site-association（host の直下）`
  - 認証の種類: `無し`
  - 条件: iOS が読む。APP_NAME・APP_SCHEME・APP_ANDROID_PACKAGE・APPLE_APP_ID の 4 つが揃うか、PASSKEY_APPLE_APP_IDS が在るときに返し、どちらも無ければ 404。applinks に載るのは 4 つが揃うときのアプリだけで、PASSKEY_APPLE_APP_IDS のアプリは webcredentials だけに載る。LEGACY_HOSTS でも送り返さない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:400-429`
  - 効く設定: ST-002（env:APPLE_APP_ID）、ST-003（env:APP_ANDROID_PACKAGE）、ST-004（env:APP_NAME）、ST-005（env:APP_SCHEME）、ST-037（env:PASSKEY_APPLE_APP_IDS）
