# 物×処理×権限: token（access・refresh）

## A-010 token（access・refresh） × 取得
- 型: 取得。処理: （無し）。元の名: introspect。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 条件つき／仕組み 該当しない
- 断るときの見え方: 見えない
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-001 accessTokens（確か）
- 約束: PRM-63（RD-63）、PRM-64（RD-64）、PRM-103（RD-103）、PRM-104（RD-104）、PRM-126（RD-126）
- 要件詳細 RD-63: introspection は、token が出た client 自身か INTROSPECTION_CLIENT_IDS の RS だけが引ける。ほかには active=false だけを返す
- 要件詳細 RD-64: introspection と mandate の消費は confidential client に限る
- 要件詳細 RD-103: Store（メモリ）は期限の切れた access token・interaction・code を読ませない
- 要件詳細 RD-104: Store（Firestore）は期限の切れた access token を読ませない
- 要件詳細 RD-126: 保存先が答えないとき、回数の上限のある口（登録・復旧のメール、DCR、CIBA の要求）、一度きりの引き換え（認可コード・refresh token・CIBA）、ログインの途中の状態（interaction）の使用、access token の口は、どれも通さずに拒む
- 入口 1: API の道 `POST /introspect`
  - 認証の種類: `client 認証（confidential に限る）`
  - 条件: confidential な client が、自分に出た access token を引ける。INTROSPECTION_CLIENT_IDS に載った client は、ほかの client に出た token も引ける。それ以外と、無効・不明・失効の token には active=false だけ返す
  - 関係の決まり方: 自: token の client_id が呼び手と同じ。他: 呼び手が INTROSPECTION_CLIENT_IDS に載っているときだけ（may_inspect）
  - 確かめ方: handler と試験（src/web/oidc.rs:2824）を読んだ
  - 根拠: `src/web/oidc.rs:628-654、src/web/oidc.rs:570-590`
  - 効く設定: ST-023（env:INTROSPECTION_CLIENT_IDS）

## A-013 token（access・refresh） × 失効させる
- 型: 動作。処理: 失効させる。元の名: revoke。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 断／仕組み 該当しない
- 断るときの見え方: 見えない
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-001 accessTokens（確か）、D-023 refreshTokens（確か）
- 約束: PRM-15（RD-15）、PRM-16（RD-16）、PRM-25（RD-25）、PRM-120（RD-120）
- 要件詳細 RD-15: 失効させた access token は、以後どの口でも通らない（RFC 7009）
- 要件詳細 RD-16: revoke は、呼んだ client 自身に出た token だけを消す。ほかの client の token・不明な token には 200 を返して何もしない
- 要件詳細 RD-25: 失効させたのに消せなかったとき、revoke は 200 でなく 503 を返す（RP に死んだと思い込ませない）
- 要件詳細 RD-120: revoke で消した token、ログアウトで消した session、止めたアカウントの session と token は、別の台でもすぐ通らない
- 入口 1: API の道 `POST /revoke`
  - 認証の種類: `client 認証（public も可）`
  - 条件: 自分に出た access token・refresh token だけを消す。ほかの client の token や不明な token でも 200 を返して何もしない
  - 関係の決まり方: 自: token の client_id が呼んだ client と同じ
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:707-750`
