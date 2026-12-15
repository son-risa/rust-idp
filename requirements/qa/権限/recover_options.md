# 物×処理×権限: 復旧の challenge（recover/options）

## A-037 復旧の challenge（recover/options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 親
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 条件つき／管理者（自分の物） 条件つき／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-007（復旧の passkey を作る画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-012 credentials（確か）、D-014 emailChallenges（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-40（RD-40）、PRM-78（RD-78）
- 要件詳細 RD-40: 登録・復旧・アカウントの token と challenge は、互いに取り違えて使えない
- 要件詳細 RD-78: 管理者・止めたアカウントには復旧を出さない
- 入口 1: API の道 `POST /recover/options`
  - 認証の種類: `メールの token`
  - 条件: 復旧の token が生き、アカウントが止まっておらず passkey を持ち、管理者でないとき（管理者は復旧できない）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:296-343、src/web/recover.rs:31-55`
