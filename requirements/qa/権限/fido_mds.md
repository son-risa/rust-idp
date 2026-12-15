# 物×処理×権限: FIDO の MDS（fido/mds）

## A-066 FIDO の MDS（fido/mds） × 試しの MDS を確かめる・置く
- 型: 動作。処理: 試しの MDS を確かめる・置く。元の名: （無し）。経由: 全体
- 権限: 匿名 条件つき／利用者（自分の物） 該当しない／利用者（自分のでない物） 条件つき／管理者（自分の物） 該当しない／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 条件つき／仕組み 該当しない
- 外部システム: X-08（FIDO の MDS の BLOB と CRL の置き場）
- 約束: PRM-88（RD-88）
- 要件詳細 RD-88: FIDO の適合試験の道は FIDO_CONFORMANCE_ENABLED=1 のときだけ在る
- 入口 1: 試験の道 `POST /fido/mds/_verify（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: FIDO_CONFORMANCE_ENABLED=1 のときだけ道が在る（本番では置かない）
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:156、src/web/mod.rs:297-305`
  - 効く設定: ST-015（env:FIDO_CONFORMANCE_ENABLED）
- 入口 2: 試験の道 `POST /fido/mds/config（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: 同上
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:157`
  - 効く設定: ST-015（env:FIDO_CONFORMANCE_ENABLED）
