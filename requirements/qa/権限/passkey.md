# 物×処理×権限: passkey

## A-034 passkey × 追加
- 型: 追加。処理: （無し）。元の名: account/passkeys/verify。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 条件つき／利用者（自分のでない物） 口無し／管理者（自分の物） 条件つき／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-011（アカウントの画面（passkey と名前））
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-06（Resend（メールの送り手））
- 記録する表: D-002 accountLocks（確か）、D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（確か）、D-024 sessions（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-81（RD-81）、PRM-124（RD-124）
- 要件詳細 RD-81: passkey の追加・削除・名前の変更は、最近 passkey で確かめたセッションだけ
- 要件詳細 RD-124: session を読む・書く・消すときに保存先が答えなければ、誤りを捨てず、成功と返さない。読めなければ「ログインしていない」とみなして進めずに 500 を返し（/authorize は RP へ server_error と state を返す）、ログアウトの確かめと、別のアカウントでログイン中かの確かめを飛ばさない。書けなければ sid cookie を渡さない。ログアウトで消せなければ、RP へ戻さず、cookie を残して、500 ともう一度押す form を返す
- 入口 1: API の道 `POST /account/passkeys/verify`
  - 認証の種類: `cookie（sid、確かめ済み）、passkey`
  - 条件: A-033 と同じ。challenge をその人のために出したとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:442-532`

## A-035 passkey × 削除
- 型: 削除。処理: （無し）。元の名: account/passkeys/delete（1 つ）。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 条件つき／利用者（自分のでない物） 口無し／管理者（自分の物） 条件つき／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-011（アカウントの画面（passkey と名前））
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-001 accessTokens（確か）、D-002 accountLocks（確か）、D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（確か）、D-023 refreshTokens（確か）、D-024 sessions（確か）
- 約束: PRM-21（RD-21）、PRM-79（RD-79）、PRM-80（RD-80）、PRM-81（RD-81）、PRM-125（RD-125）、PRM-160（RD-160）
- 要件詳細 RD-21: passkey を消すと、ほかの端末のセッションと token を失効させる
- 要件詳細 RD-79: 最後の passkey は消せない（2 つを同時に消しても 1 つは残る）
- 要件詳細 RD-80: 復旧の前からの passkey は、復旧から 1 日は消せない
- 要件詳細 RD-81: passkey の追加・削除・名前の変更は、最近 passkey で確かめたセッションだけ
- 要件詳細 RD-125: アカウントの失効（凍結・削除・passkey の削除と全削除・回復）で、探せなかった種類か、見つけたが消せなかった session・token が 1 件でもあれば、完了と返さずに誤りを返し、監査ログにその数を残す。削除はアカウントを消さずに残す。passkey の削除は、失効 → 消す → 失効の順にし、どちらの失効が足りなくても誤りを返す（1 回目が足りなければ、アカウントの画面の削除は passkey を消さない）
- 要件詳細 RD-160: 消した passkey は、古い形の欄からも、使った記録の書き込みからも戻らない
- 入口 1: API の道 `POST /account/passkeys/delete`
  - 認証の種類: `cookie（sid、確かめ済み）`
  - 条件: 最後の 1 つは消せない。復旧したばかりの passkey は消せない。消したら、ほかのセッションと token を失効させる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:539-624`

## A-038 passkey × 置換
- 型: 置換。処理: （無し）。元の名: recover/verify（今の passkey を新しい 1 つに替える）。経由: 親
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 条件つき／管理者（自分の物） 条件つき／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-007（復旧の passkey を作る画面）、SC-037（passkey が足された知らせのメール）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）、X-06（Resend（メールの送り手））
- 記録する表: D-001 accessTokens（確か）、D-002 accountLocks（確か）、D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（確か）、D-014 emailChallenges（確か）、D-018 interactions（確か）、D-023 refreshTokens（確か）、D-024 sessions（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-22（RD-22）、PRM-124（RD-124）、PRM-125（RD-125）、PRM-148（RD-148）、PRM-169（RD-169）
- 要件詳細 RD-22: 復旧で新しい passkey を足すと、ほかのセッションと token を失効させる（ほかの passkey は残す）
- 要件詳細 RD-124: session を読む・書く・消すときに保存先が答えなければ、誤りを捨てず、成功と返さない。読めなければ「ログインしていない」とみなして進めずに 500 を返し（/authorize は RP へ server_error と state を返す）、ログアウトの確かめと、別のアカウントでログイン中かの確かめを飛ばさない。書けなければ sid cookie を渡さない。ログアウトで消せなければ、RP へ戻さず、cookie を残して、500 ともう一度押す form を返す
- 要件詳細 RD-125: アカウントの失効（凍結・削除・passkey の削除と全削除・回復）で、探せなかった種類か、見つけたが消せなかった session・token が 1 件でもあれば、完了と返さずに誤りを返し、監査ログにその数を残す。削除はアカウントを消さずに残す。passkey の削除は、失効 → 消す → 失効の順にし、どちらの失効が足りなくても誤りを返す（1 回目が足りなければ、アカウントの画面の削除は passkey を消さない）
- 要件詳細 RD-148: 凍結したアカウントは、passkey を作り直しても凍結が解けない（passkey が 1 つも無くなった後に作り直しても同じ）
- 要件詳細 RD-169: 招待からの登録は氏名を要り、氏名で断った試しでは招待を使い切らない。復旧のリンクは、失敗した試しでは使い切らない
- 入口 1: API の道 `POST /recover/verify`
  - 認証の種類: `メールの token、passkey`
  - 条件: A-037 と同じ。新しい passkey を足し、前の passkey とセッション・token を失効させ、知らせのメールを送る
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:352-490、src/web/recover.rs:494-529`
  - 疑い・残り: メールの受け箱を取られると passkey を替えられる（管理者を除く）。受け箱が本人の確かめの要になっている

## A-044 passkey × 削除
- 型: 削除。処理: （無し）。元の名: admin/users/delete-passkeys（全部）。経由: 親
- 権限: 匿名 断／利用者（自分の物） 口無し／利用者（自分のでない物） 口無し／管理者（自分の物） 断／管理者（自分のでない物） 条件つき／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-018（利用者の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-001 accessTokens（確か）、D-002 accountLocks（確か）、D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-012 credentials（見込み）、D-023 refreshTokens（確か）、D-024 sessions（確か）
- 約束: PRM-70（RD-70）、PRM-73（RD-73）、PRM-125（RD-125）、PRM-160（RD-160）
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 要件詳細 RD-73: 管理者は自分の passkey・ほかの管理者の passkey を管理画面から消せない
- 要件詳細 RD-125: アカウントの失効（凍結・削除・passkey の削除と全削除・回復）で、探せなかった種類か、見つけたが消せなかった session・token が 1 件でもあれば、完了と返さずに誤りを返し、監査ログにその数を残す。削除はアカウントを消さずに残す。passkey の削除は、失効 → 消す → 失効の順にし、どちらの失効が足りなくても誤りを返す（1 回目が足りなければ、アカウントの画面の削除は passkey を消さない）
- 要件詳細 RD-160: 消した passkey は、古い形の欄からも、使った記録の書き込みからも戻らない
- 入口 1: 管理画面の道 `POST /admin/users/{account_id}/delete-passkeys`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。自分と管理者の passkey は消せない（409）。アカウントと sub は残る
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:1984）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:560-600`

## A-068 passkey × 置き場を移す
- 型: 動作。処理: 置き場を移す。元の名: migrate-credentials。経由: 全体
- 権限: 行なし（権限の列の誰にも道が無い。）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-002 accountLocks（確か）、D-003 accounts（確か）、D-012 credentials（確か）
- 注: 運用者が運用の道具（CLI）で打つだけ。権限の列は運用者を持たない
- 約束: なし
- 入口 1: 運用の道具（CLI） `migrate-credentials`
  - 確かめ方: 運用者が打つ。passkey の記録を新しい置き場へ移す
  - 根拠: `src/gcp.rs:863`
