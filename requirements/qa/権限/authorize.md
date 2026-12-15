# 物×処理×権限: 認可の要求（authorize）

## A-003 認可の要求（authorize） × 追加
- 型: 追加。処理: （無し）。元の名: authorize。経由: 直接
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-040（サインイン）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-008 authCodes（確か）、D-011 clients（確か）、D-018 interactions（確か）、D-020 parRequests（確か）、D-024 sessions（確か）、D-026 static_clients（見込み）
- 約束: PRM-27（RD-27）、PRM-46（RD-46）、PRM-59（RD-59）、PRM-95（RD-95）、PRM-113（RD-113）、PRM-114（RD-114）、PRM-115（RD-115）、PRM-116（RD-116）、PRM-117（RD-117）、PRM-122（RD-122）、PRM-124（RD-124）、PRM-127（RD-127）、PRM-134（RD-134）、PRM-151（RD-151）、PRM-162（RD-162）
- 要件詳細 RD-27: PKCE の code_challenge_method は S256 だけを受ける（省略は plain とみなして断る）。public client には PKCE が要る
- 要件詳細 RD-46: authorize の redirect_uri は、登録値とバイト単位で完全一致するときだけ受ける（正規化・前方一致をしない）。合わなければ RP へ返さない
- 要件詳細 RD-59: authorize の response_type は code だけ、scope には openid が要る
- 要件詳細 RD-95: prompt=none・max_age・prompt=login の決まりどおりにセッションを使うか聞き直す
- 要件詳細 RD-113: 応答に載せた値は、区切りの文字や非 ASCII があっても、変えずに RP へ届く。ほかの名の値を作らない
- 要件詳細 RD-114: redirect_uri がもともと持つ query は、残して届ける
- 要件詳細 RD-115: 届け先は、渡した redirect_uri だけ。port・path・末尾の `/` も変えない
- 要件詳細 RD-116: 確かめは、同じ要求には、何度・どの順で回しても同じ答えを返す
- 要件詳細 RD-117: 確かめが断るときは、認可の応答で RP に返せる誤りだけを使う（invalid_client などは使わない）
- 要件詳細 RD-122: 台が入れ替わっても（ログインの途中で台が止まり、新しい台が立っても）、ログインの途中の状態・session・認可コード・access token は保存先に残り、新しい台で続きができる
- 要件詳細 RD-124: session を読む・書く・消すときに保存先が答えなければ、誤りを捨てず、成功と返さない。読めなければ「ログインしていない」とみなして進めずに 500 を返し（/authorize は RP へ server_error と state を返す）、ログアウトの確かめと、別のアカウントでログイン中かの確かめを飛ばさない。書けなければ sid cookie を渡さない。ログアウトで消せなければ、RP へ戻さず、cookie を残して、500 ともう一度押す form を返す
- 要件詳細 RD-127: ciba:approve の scope は、登録の scope に ciba:approve が書かれた client だけが求められる。ほかの client が /authorize（PAR 経由も）や CIBA の要求で求めれば invalid_scope で断り、refresh でも元の scope に無い ciba:approve を足せない（断った refresh は refresh token を使わせない）。DCR で登録した client には付かない
- 要件詳細 RD-134: PAR を必須にした client では、/authorize は request_uri を経ない要求を invalid_request で断り、code を出さない。request_uri で来た要求は預けた値だけで進み、フロントチャネルに並べた scope・code_challenge などで上書きしない
- 要件詳細 RD-151: 登録の無い client_id は、none の client 認証でも通さない（authorize でも token の口でも invalid_client で断る）
- 要件詳細 RD-162: 期限の切れたログインの画面は、名指した client が登録した入口（initiate_login_uri）にだけ iss を添えて戻し、入口の無い client と知らない client には戻さない
- 入口 1: API の道 `GET /authorize`
  - 認証の種類: `無し（sid の cookie があれば SSO に使う）`
  - 条件: client_id が解決でき redirect_uri が登録と一致するとき（合わなければ RP へ返さず画面に誤りを出す）。require_par の client は PAR の request_uri が要る。PAR の request_uri は作った client だけが使える。sid のセッションが prompt・max_age を満たせば、ログインの画面を出さずに code を出す
  - 関係の決まり方: 自: sid のセッションの本人として code を受ける。他: ほかの client が預けた request_uri を使う
  - 確かめ方: handler を読んだ。RP の列は、この道をブラウザが呼ぶので該当しないとした（RP の条件は条件の文に書いた）
  - 根拠: `src/web/oidc.rs:93-284、src/web/oidc.rs:156-164、src/web/oidc.rs:206-212、src/web/oidc.rs:240-251`

## A-004 認可の要求（authorize） × 再開する
- 型: 動作。処理: 再開する。元の名: authorize/resume。経由: 直接
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-008 authCodes（確か）、D-011 clients（確か）、D-018 interactions（確か）、D-020 parRequests（確か）、D-026 static_clients（見込み）
- 約束: PRM-10（RD-10）、PRM-38（RD-38）、PRM-108（RD-108）、PRM-122（RD-122）、PRM-126（RD-126）
- 要件詳細 RD-10: ログインの interaction は 1 度だけ /authorize/resume に使える（並走でも 1 本）
- 要件詳細 RD-38: ログインは、それを始めたブラウザでだけ完了し、取り消せる（interaction の印の cookie）
- 要件詳細 RD-108: 保存先が答えられないときは閉じる（回転・interaction・nonce の消費を通さず、5xx にする）
- 要件詳細 RD-122: 台が入れ替わっても（ログインの途中で台が止まり、新しい台が立っても）、ログインの途中の状態・session・認可コード・access token は保存先に残り、新しい台で続きができる
- 要件詳細 RD-126: 保存先が答えないとき、回数の上限のある口（登録・復旧のメール、DCR、CIBA の要求）、一度きりの引き換え（認可コード・refresh token・CIBA）、ログインの途中の状態（interaction）の使用、access token の口は、どれも通さずに拒む
- 入口 1: API の道 `GET /authorize/resume`
  - 認証の種類: `cookie（印 __Host-ix_{uid}）`
  - 条件: ログインを始めたブラウザの印があり、ログインを済ませた interaction のときだけ。interaction は 1 度だけ使える
  - 関係の決まり方: 他: ほかのブラウザが始めた interaction
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:286-352、src/web/mod.rs:79-91`

## A-005 認可の要求（authorize） × 取得
- 型: 取得。処理: （無し）。元の名: ログインの画面。経由: 直接
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-001（passkey でサインインする画面）、SC-002（別のブラウザで始めたサインインの案内）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）、D-018 interactions（確か）、D-026 static_clients（見込み）
- 約束: PRM-38（RD-38）、PRM-162（RD-162）
- 要件詳細 RD-38: ログインは、それを始めたブラウザでだけ完了し、取り消せる（interaction の印の cookie）
- 要件詳細 RD-162: 期限の切れたログインの画面は、名指した client が登録した入口（initiate_login_uri）にだけ iss を添えて戻し、入口の無い client と知らない client には戻さない
- 入口 1: 画面の道 `GET /login/{uid}`
  - 認証の種類: `cookie（印）`
  - 条件: 始めたブラウザだけにログインの画面を出す。interaction が切れていれば、その client の initiate_login_uri へ送り直す
  - 関係の決まり方: 他: ほかのブラウザ（印が合わない）。ほかのブラウザには画面を出さず、client の入口へ誘う
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/login.rs:18-145`

## A-006 認可の要求（authorize） × 取り消す
- 型: 動作。処理: 取り消す。元の名: login/cancel。経由: 直接
- 権限: 匿名 条件つき／利用者（自分の物） 条件つき／利用者（自分のでない物） 断／管理者（自分の物） 条件つき／管理者（自分のでない物） 断／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-010（取り消す）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）、D-018 interactions（確か）、D-026 static_clients（見込み）
- 約束: PRM-38（RD-38）
- 要件詳細 RD-38: ログインは、それを始めたブラウザでだけ完了し、取り消せる（interaction の印の cookie）
- 入口 1: 画面の道 `GET /login/{uid}/cancel`
  - 認証の種類: `cookie（印）`
  - 条件: 始めたブラウザだけが取り消せる。登録済みの redirect_uri へ access_denied を返す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:356-404`
