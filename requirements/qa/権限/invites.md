# 物×処理×権限: 招待（invites）

## A-039 招待（invites） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 全体
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 条件つき／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-07（client の jwks_uri（RP の公開鍵の置き場））
- 記録する表: D-003 accounts（確か）、D-012 credentials（確か）、D-014 emailChallenges（確か）
- 約束: PRM-57（RD-57）、PRM-76（RD-76）、PRM-170（RD-170）
- 要件詳細 RD-57: 招待の return_to は、その client の登録した origin の下だけ
- 要件詳細 RD-76: 招待とアカウントの凍結を頼めるのは、INVITE_CLIENT_IDS に載った confidential client だけ
- 要件詳細 RD-170: 招待を頼まれたアドレスが登録済みなら、招待のリンクを出さない
- 入口 1: API の道 `POST /invites`
  - 認証の種類: `client 認証（INVITE_CLIENT_IDS の client）`
  - 条件: confidential で INVITE_CLIENT_IDS に載った client だけ。止まったアカウント宛てには status=disabled を返す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:527-589、src/web/register.rs:592-610`
  - 効く設定: ST-024（env:INVITE_CLIENT_IDS）
