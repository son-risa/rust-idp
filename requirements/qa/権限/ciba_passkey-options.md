# 物×処理×権限: CIBA の承認の challenge（ciba/passkey-options）

## A-023 CIBA の承認の challenge（ciba/passkey-options） × 追加
- 型: 追加。処理: （無し）。元の名: （無し）。経由: 親
- 権限: 匿名 断／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 見えない
- 画面: SC-015（CIBA の要求を承認する画面）、SC-039（試しの RP の profile の画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-004 accountsByUuid（確か）、D-010 cibaRequests（確か）、D-012 credentials（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-84（RD-84）、PRM-128（RD-128）、PRM-173（RD-173）、PRM-174（RD-174）
- 要件詳細 RD-84: CIBA の要求の challenge・拒否は、その要求の宛先の利用者だけができる
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-173: CIBA の承認の challenge は出した時刻を持つ。全部の端末からのログアウトの時刻以前に出した challenge では、passkey の署名が正しくても承認できない。出した時刻の無い challenge も同じく扱う。その時刻より後に出した challenge では承認できる
- 要件詳細 RD-174: CIBA の承認の画面は、session が無いとき、承認の challenge を求める口が 401 を返したとき、承認の口が本文 sign-in required の 401 を返したときに、サインインし直す案内を ?next=ciba の印つきの link で出す。サインインの後は承認の画面へ戻す。印は admin と ciba だけを受け、URL は持ち回らない
- 入口 1: API の道 `POST /ciba/{auth_req_id}/passkey-options`
  - 認証の種類: `cookie（sid、自分の origin から）か access token`
  - 条件: 要求の宛先の利用者だけ。名乗りが無ければ 401、cookie で他の origin から来れば 403、宛先が違うか期限切れなら 404
  - 関係の決まり方: 自: 要求の宛先（account）が名乗った人
  - 確かめ方: handler と試験（src/web/ciba.rs:938-1082）を読んだ
  - 根拠: `src/web/ciba.rs:617-676、src/web/ciba.rs:576-613`
