# 物×処理×権限: ログインの challenge（login/passkey/options）

## A-007 ログインの challenge（login/passkey/options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 親
- 権限: 匿名 可／利用者（自分の物） 可／利用者（自分のでない物） 可／管理者（自分の物） 可／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 画面: SC-001（passkey でサインインする画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-025 webauthnChallenges（確か）
- 約束: PRM-61（RD-61）、PRM-122（RD-122）
- 要件詳細 RD-61: ログインの passkey options は登録の有無を漏らさない（本文を読まず、allowCredentials はいつも空）
- 要件詳細 RD-122: 台が入れ替わっても（ログインの途中で台が止まり、新しい台が立っても）、ログインの途中の状態・session・認可コード・access token は保存先に残り、新しい台で続きができる
- 入口 1: API の道 `POST /login/{uid}/passkey/options`
  - 認証の種類: `無し`
  - 条件: 誰でも challenge を作れる。本文は読まず、いつも allowCredentials を空で返す（登録の有無で応答が変わらない）。利用者は verify で assertion の userHandle から引く
  - 確かめ方: handler と試験（src/web/flow_tests.rs:442）を読んだ
  - 根拠: `src/web/login.rs:186-220`
