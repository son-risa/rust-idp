# Objects × operations × permissions: FIDO の適合試験の登録（fido/attestation）

## A-064 FIDO の適合試験の登録（fido/attestation） × 試しに登録する
- Page: https://docs.amate.ai/idp/requirements/#op-A-064
- Type: 動作. Operation: 試しに登録する. Original name: (none). Via: 全体
- Permissions: 匿名 条件つき / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 条件つき / 仕組み 該当しない
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-016 fidoChallenges (sure), D-017 fidoCredentials (sure)
- Promises: PRM-88 (RD-88)
- Requirement detail RD-88: The FIDO conformance test routes exist only when FIDO_CONFORMANCE_ENABLED=1.
- Entry 1: 試験の道 `POST /fido/attestation/options（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: FIDO_CONFORMANCE_ENABLED=1 のときだけ道が在る（本番では置かない）
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:151, src/web/mod.rs:297-305`
  - Settings that apply: ST-015 (env:FIDO_CONFORMANCE_ENABLED)
- Entry 2: 試験の道 `POST /fido/attestation/result（host の直下・試験の時だけ）`
  - 認証の種類: `無し`
  - 条件: 同上
  - 確かめ方: router を読んだ
  - 根拠: `src/fido/mod.rs:152`
  - Settings that apply: ST-015 (env:FIDO_CONFORMANCE_ENABLED)
