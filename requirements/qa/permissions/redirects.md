# Objects × operations × permissions: 道の送り返し

## A-061 道の送り返し × BASE_PATH へ送る
- Page: https://docs.amate.ai/idp/requirements/#op-A-061
- Type: 動作. Operation: BASE_PATH へ送る. Original name: (none). Via: 全体
- Permissions: 匿名 可 / 利用者 (自分の物) 該当しない / 利用者 (自分のでない物) 可 / 管理者 (自分の物) 該当しない / 管理者 (自分のでない物) 可 / RP (自分の物) 該当しない / RP (自分のでない物) 可 / 仕組み 該当しない
- Promises: PRM-139 (RD-139)
- Requirement detail RD-139: In a deployment with BASE_PATH set, opening / at the root of the host or {BASE_PATH}/ redirects to the {BASE_PATH} entry page.
- Entry 1: 送り返しの道 `GET /（host の直下）`
  - 認証の種類: `無し`
  - 条件: BASE_PATH が空でないときだけ在る
  - 確かめ方: router を読んだ
  - 根拠: `src/web/mod.rs:513-519`
  - Settings that apply: ST-006 ()
- Entry 2: 送り返しの道 `GET {BASE_PATH}/（host の直下）`
  - 認証の種類: `無し`
  - 条件: BASE_PATH が空でないときだけ在る
  - 確かめ方: router を読んだ
  - 根拠: `src/web/mod.rs:520-526`
  - Settings that apply: ST-006 ()
