# 物×処理×権限: passkey を足す challenge（account/passkeys/options）

## A-033 passkey を足す challenge（account/passkeys/options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 条件つき／利用者（自分のでない物） 口無し／管理者（自分の物） 条件つき／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-011（アカウントの画面（passkey と名前））
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-40（RD-40）、PRM-81（RD-81）、PRM-83（RD-83）
- 要件詳細 RD-40: 登録・復旧・アカウントの token と challenge は、互いに取り違えて使えない
- 要件詳細 RD-81: passkey の追加・削除・名前の変更は、最近 passkey で確かめたセッションだけ
- 要件詳細 RD-83: passkey は 1 人 10 個まで
- 入口 1: API の道 `POST /account/passkeys/options`
  - 認証の種類: `cookie（sid、確かめ済み）`
  - 条件: 最近 passkey で確かめたセッションで、passkey が上限の数より少ないとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:401-435、src/web/account.rs:97-111`
