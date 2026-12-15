# 物×処理×権限: 端末の通知先（ciba/fcm-tokens）

## A-022 端末の通知先（ciba/fcm-tokens） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-015 fcmTokens（確か）、D-027 fcmDevices（確か）
- 約束: PRM-128（RD-128）、PRM-131（RD-131）
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-131: 端末の push の token は、最後に登録した利用者のものとし、承認の知らせはその利用者宛てのものだけがその端末へ届く。別の利用者が同じ token を登録すれば、前の利用者宛ての知らせはその端末へ行かない（古い形で残った登録からも行かない）。1 人の端末は新しい順に 10 台まで。アカウントを消すと、その人の端末の登録をすべて消し、ほかの人の端末は残す
- 入口 1: API の道 `POST /ciba/fcm-tokens`
  - 認証の種類: `access token`
  - 条件: token の本人の通知先として保存する
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:157-184`

## A-073 端末の通知先（ciba/fcm-tokens） × 削除
- 型: 削除。処理: （無し）。元の名: （無し）。経由: 尋ねた人
- 権限: 匿名 断／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-015 fcmTokens（確か）、D-027 fcmDevices（確か）
- 約束: PRM-128（RD-128）、PRM-132（RD-132）
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-132: 端末の通知先の削除（DELETE /ciba/fcm-tokens）は、呼んだ利用者が持ち主の token だけを消す。ほかの利用者の token・知らない token にも 204 を返して何も消さず、登録の有無を漏らさない。端末の置き場を読み書きできなければ 500 を返し、消えたと答えない
- 入口 1: API の道 `DELETE /ciba/fcm-tokens`
  - 認証の種類: `access token`
  - 条件: token の本人が登録した通知先だけを消す。ほかの人の token・知らない token にも 204 を返し、有無を漏らさない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:193-213、src/fcm.rs:146-161`
