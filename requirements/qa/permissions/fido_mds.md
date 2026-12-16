# Objects × operations × permissions: FIDO の MDS（fido/mds）

## A-066 FIDO の MDS（fido/mds） × 試しの MDS を確かめる・置く
- Page: https://docs.amate.ai/idp/requirements/#op-A-066
- Type: 動作. Operation: 試しの MDS を確かめる・置く. Original name: (none). Via: 全体
- Permissions: 匿名 条件つき / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 条件つき / 仕組み 該当しない
- External systems: X-08 (FIDO の MDS の BLOB と CRL の置き場)
- Promises: PRM-88 (RD-88)
- Requirement detail RD-88: The FIDO conformance test routes exist only when FIDO_CONFORMANCE_ENABLED=1.
- Entry 1: 試験の道 `POST /fido/mds/_verify（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: FIDO_CONFORMANCE_ENABLED=1 のときだけ道が在る（本番では置かない）
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:156, src/web/mod.rs:297-305`
  - Settings that apply: ST-015 (env:FIDO_CONFORMANCE_ENABLED)
- Entry 2: 試験の道 `POST /fido/mds/config（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: 同上
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:157`
  - Settings that apply: ST-015 (env:FIDO_CONFORMANCE_ENABLED)
