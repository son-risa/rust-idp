# 物×処理×権限: サインインの challenge（account/signin/options）

## A-031 サインインの challenge（account/signin/options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 全体
- 権限: 匿名 可／利用者（自分の物） 可／利用者（自分のでない物） 可／管理者（自分の物） 可／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 画面: SC-007（復旧の passkey を作る画面）、SC-011（アカウントの画面（passkey と名前））
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-124（RD-124）
- 要件詳細 RD-124: session を読む・書く・消すときに保存先が答えなければ、誤りを捨てず、成功と返さない。読めなければ「ログインしていない」とみなして進めずに 500 を返し（/authorize は RP へ server_error と state を返す）、ログアウトの確かめと、別のアカウントでログイン中かの確かめを飛ばさない。書けなければ sid cookie を渡さない。ログアウトで消せなければ、RP へ戻さず、cookie を残して、500 ともう一度押す form を返す
- 入口 1: API の道 `POST /account/signin/options`
  - 認証の種類: `無し（cookie（sid）があれば passkey を絞る）`
  - 条件: 誰でも challenge を作れる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:330-372`
