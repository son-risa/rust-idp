# 物×処理×権限: FIDO の適合試験の登録（fido/attestation）

## A-064 FIDO の適合試験の登録（fido/attestation） × 試しに登録する
- 型: 動作。処理: 試しに登録する。元の名: （無し）。経由: 全体
- 権限: 匿名 条件つき／利用者（自分の物） 該当しない／利用者（自分のでない物） 条件つき／管理者（自分の物） 該当しない／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 条件つき／仕組み 該当しない
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-016 fidoChallenges（確か）、D-017 fidoCredentials（確か）
- 約束: PRM-88（RD-88）
- 要件詳細 RD-88: FIDO の適合試験の道は FIDO_CONFORMANCE_ENABLED=1 のときだけ在る
- 入口 1: 試験の道 `POST /fido/attestation/options（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: FIDO_CONFORMANCE_ENABLED=1 のときだけ道が在る（本番では置かない）
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:151、src/web/mod.rs:297-305`
  - 効く設定: ST-015（env:FIDO_CONFORMANCE_ENABLED）
- 入口 2: 試験の道 `POST /fido/attestation/result（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: 同上
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:152`
  - 効く設定: ST-015（env:FIDO_CONFORMANCE_ENABLED）
