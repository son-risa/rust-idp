# 物×処理×権限: 利用者の claims（userinfo）

## A-016 利用者の claims（userinfo） × 取得
- 型: 取得。処理: （無し）。元の名: userinfo。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 可／RP（自分のでない物） 条件つき／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-039（試しの RP の profile の画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-004 accountsByUuid（確か）、D-021 profiles（確か）
- 約束: PRM-8（RD-8）、PRM-28（RD-28）、PRM-31（RD-31）、PRM-66（RD-66）、PRM-103（RD-103）、PRM-104（RD-104）、PRM-122（RD-122）、PRM-167（RD-167）
- 要件詳細 RD-8: DPoP proof の jti は 1 度だけ受ける（リプレイを断る）
- 要件詳細 RD-28: DPoP に束縛した access token は、束縛した鍵の proof が無いと使えない（RS 側の cnf.jkt の照合）
- 要件詳細 RD-31: DPoP proof は、署名・埋め込んだ鍵・typ・alg・htm・htu・iat の窓・ath が合うときだけ受ける
- 要件詳細 RD-66: userinfo は token の scope で許した claim だけを返す（sub はいつも返す）
- 要件詳細 RD-103: Store（メモリ）は期限の切れた access token・interaction・code を読ませない
- 要件詳細 RD-104: Store（Firestore）は期限の切れた access token を読ませない
- 要件詳細 RD-122: 台が入れ替わっても（ログインの途中で台が止まり、新しい台が立っても）、ログインの途中の状態・session・認可コード・access token は保存先に残り、新しい台で続きができる
- 要件詳細 RD-167: id_token と userinfo の sub はアカウントの id で、メールのアドレスを使わない。passkey を作り直しても変わらない
- 入口 1: API の道 `GET /userinfo`
  - 認証の種類: `access token（Bearer か DPoP）`
  - 条件: token の scope で許した claim だけ返す。DPoP に束縛した token は proof が要る
  - 関係の決まり方: RP の他: token を持てば通る（Bearer は持ち手を確かめない）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1106-1123、src/web/oidc.rs:1181-1183、src/web/mod.rs:1024-1089`
- 入口 2: API の道 `POST /userinfo`
  - 認証の種類: `access token（body の access_token も可）`
  - 条件: GET と同じ
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1186-1195`
