# 物×処理×権限: 登録の challenge（signup/passkey/options）

## A-028 登録の challenge（signup/passkey/options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 親
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 条件つき／管理者（自分の物） 条件つき／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-005（登録の passkey を作る画面）、SC-006（招待の passkey を作る画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-012 credentials（確か）、D-014 emailChallenges（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-14（RD-14）
- 要件詳細 RD-14: 登録の後に残ったメールの token・招待では、もう passkey を作れない
- 入口 1: API の道 `POST /signup/passkey/options`
  - 認証の種類: `メールの token`
  - 条件: 生きた token を持ち、そのアドレスがまだ登録されていないとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:760-826、src/web/register.rs:733-753`
