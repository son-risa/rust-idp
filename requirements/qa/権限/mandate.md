# 物×処理×権限: 支払いの委任（mandate）

## A-011 支払いの委任（mandate） × 使い切る
- 型: 動作。処理: 使い切る。元の名: oauth/mandate/consume。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 条件つき／仕組み 該当しない
- 断るときの見え方: 見えない
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-001 accessTokens（確か）
- 約束: PRM-5（RD-5）、PRM-64（RD-64）、PRM-65（RD-65）
- 要件詳細 RD-5: access token の mandate は 1 度だけ使い切れる（CAS）
- 要件詳細 RD-64: introspection と mandate の消費は confidential client に限る
- 要件詳細 RD-65: mandate の消費も、token が出た client 自身か INTROSPECTION_CLIENT_IDS の RS だけ
- 入口 1: API の道 `POST /oauth/mandate/consume`
  - 認証の種類: `client 認証（confidential に限る）`
  - 条件: confidential な client が、自分に出た access token の mandate を 1 度だけ使い切る（CAS）。INTROSPECTION_CLIENT_IDS に載った client は、ほかの client に出た token のものも使い切れる。それ以外には consumed=false だけ返す
  - 関係の決まり方: 自: token の client_id が呼び手と同じ。他: 呼び手が INTROSPECTION_CLIENT_IDS に載っているときだけ（may_inspect）
  - 確かめ方: handler と試験（src/web/oidc.rs:2824）を読んだ
  - 根拠: `src/web/oidc.rs:658-700、src/web/oidc.rs:579-590`
  - 効く設定: ST-023（env:INTROSPECTION_CLIENT_IDS）
