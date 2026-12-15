# 物×処理×権限: CIBA の要求（ciba）

## A-020 CIBA の要求（ciba） × 一覧
- 型: 一覧。処理: （無し）。元の名: 待っている要求。経由: 尋ねた人
- 権限: 匿名 入口で違う／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 入口で違う
- 画面: SC-015（CIBA の要求を承認する画面）、SC-039（試しの RP の profile の画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-009 cibaHistory（確か）、D-010 cibaRequests（確か）
- 約束: PRM-128（RD-128）、PRM-129（RD-129）、PRM-174（RD-174）
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-129: 承認待ちの一覧（/ciba の画面と /ciba/pending）と答えた要求の履歴（/ciba/history）は、名乗った利用者宛ての要求だけを返す
- 要件詳細 RD-174: CIBA の承認の画面は、session が無いとき、承認の challenge を求める口が 401 を返したとき、承認の口が本文 sign-in required の 401 を返したときに、サインインし直す案内を ?next=ciba の印つきの link で出す。サインインの後は承認の画面へ戻す。印は admin と ciba だけを受け、URL は持ち回らない
- 入口 1: 画面の道 `GET /ciba`
  - 権限: 匿名 条件つき／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
  - 断るときの見え方: 断る
  - 認証の種類: `cookie（sid）`
  - 条件: ログインしていなければ、サインインへの案内を出す。自分宛ての待っている要求だけ並べる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:450-558`
- 入口 2: API の道 `GET /ciba/pending`
  - 権限: 匿名 断／利用者（自分の物） 可／利用者（自分のでない物） 口無し／管理者（自分の物） 可／管理者（自分のでない物） 口無し／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
  - 断るときの見え方: 断る
  - 認証の種類: `access token`
  - 条件: token の本人宛ての要求だけ返す。ついでに期限の切れた要求を片づける
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:70-114`

## A-024 CIBA の要求（ciba） × 承認する
- 型: 動作。処理: 承認する。元の名: approve。経由: 直接
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-015（CIBA の要求を承認する画面）、SC-039（試しの RP の profile の画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-003 accounts（確か）、D-009 cibaHistory（確か）、D-010 cibaRequests（確か）、D-012 credentials（確か）、D-025 webauthnChallenges（確か）
- 約束: PRM-20（RD-20）、PRM-36（RD-36）、PRM-37（RD-37）、PRM-85（RD-85）、PRM-124（RD-124）、PRM-150（RD-150）、PRM-173（RD-173）、PRM-174（RD-174）
- 要件詳細 RD-20: 止めた・消したアカウントは、code・refresh token・CIBA のどれからも token を得られず、ログインも CIBA の承認もできない
- 要件詳細 RD-36: CIBA の承認は具体的な mandate に結び、承認された mandate だけを token に載せる
- 要件詳細 RD-37: CIBA の承認の challenge は、その要求のために出したものだけが効く
- 要件詳細 RD-85: CIBA の承認には、宛先の利用者の passkey が要る（ほかの人の passkey では通らない）
- 要件詳細 RD-124: session を読む・書く・消すときに保存先が答えなければ、誤りを捨てず、成功と返さない。読めなければ「ログインしていない」とみなして進めずに 500 を返し（/authorize は RP へ server_error と state を返す）、ログアウトの確かめと、別のアカウントでログイン中かの確かめを飛ばさない。書けなければ sid cookie を渡さない。ログアウトで消せなければ、RP へ戻さず、cookie を残して、500 ともう一度押す form を返す
- 要件詳細 RD-150: CIBA の要求の承認と拒否は、待っている要求にだけ効く。並走しても先の 1 つだけが効き、答えた後から変えられない
- 要件詳細 RD-173: CIBA の承認の challenge は出した時刻を持つ。全部の端末からのログアウトの時刻以前に出した challenge では、passkey の署名が正しくても承認できない。出した時刻の無い challenge も同じく扱う。その時刻より後に出した challenge では承認できる
- 要件詳細 RD-174: CIBA の承認の画面は、session が無いとき、承認の challenge を求める口が 401 を返したとき、承認の口が本文 sign-in required の 401 を返したときに、サインインし直す案内を ?next=ciba の印つきの link で出す。サインインの後は承認の画面へ戻す。印は admin と ciba だけを受け、URL は持ち回らない
- 入口 1: API の道 `POST /ciba/{auth_req_id}/approve`
  - 認証の種類: `passkey（ログインは要らない）`
  - 条件: challenge がこの要求のために出たもので、宛先の利用者の passkey の署名が合い、アカウントが止まっておらず、要求が待ちのとき
  - 関係の決まり方: 他: ほかの人の passkey は宛先と合わない
  - 確かめ方: handler と試験（src/web/ciba.rs:938-976）を読んだ
  - 根拠: `src/web/ciba.rs:678-784`

## A-025 CIBA の要求（ciba） × 拒否する
- 型: 動作。処理: 拒否する。元の名: reject。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 見えない
- 画面: SC-015（CIBA の要求を承認する画面）、SC-039（試しの RP の profile の画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-009 cibaHistory（確か）、D-010 cibaRequests（確か）
- 約束: PRM-84（RD-84）、PRM-128（RD-128）、PRM-150（RD-150）
- 要件詳細 RD-84: CIBA の要求の challenge・拒否は、その要求の宛先の利用者だけができる
- 要件詳細 RD-128: 承認の口（/ciba/pending・/ciba/history・/ciba/fcm-tokens の登録と削除、/ciba/{auth_req_id}/passkey-options と /reject の access token の道）は、scope に ciba:approve を持ち、その client の今の登録がまだ ciba:approve を許している access token だけを受ける。ほかの token は、利用者が同じでも 403 で断り、要求も通知先も変えない。Authorization の見出しがあれば、値が壊れていても cookie の道に落とさない
- 要件詳細 RD-150: CIBA の要求の承認と拒否は、待っている要求にだけ効く。並走しても先の 1 つだけが効き、答えた後から変えられない
- 入口 1: API の道 `POST /ciba/{auth_req_id}/reject`
  - 認証の種類: `cookie（sid、自分の origin から）か access token`
  - 条件: 要求の宛先の利用者だけ。期限切れは 409 で拒否として確定させない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:786-822、src/web/ciba.rs:576-613`
