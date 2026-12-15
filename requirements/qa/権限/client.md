# 物×処理×権限: client

## A-012 client × 追加
- 型: 追加。処理: （無し）。元の名: oauth/register（DCR）。経由: 全体
- 権限: 匿名 条件つき／利用者（自分の物） 該当しない／利用者（自分のでない物） 該当しない／管理者（自分の物） 該当しない／管理者（自分のでない物） 該当しない／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）、D-013 dcrTokens（確か）
- 約束: PRM-4（RD-4）、PRM-13（RD-13）、PRM-54（RD-54）、PRM-55（RD-55）、PRM-56（RD-56）、PRM-58（RD-58）、PRM-89（RD-89）、PRM-98（RD-98）、PRM-107（RD-107）、PRM-118（RD-118）、PRM-126（RD-126）、PRM-153（RD-153）、PRM-159（RD-159）
- 要件詳細 RD-4: 使い捨ての Initial Access Token は client を 1 つ作ったら消え、2 度目の登録を通さない（reusable の IAT だけが例外）
- 要件詳細 RD-13: IAT と client_secret は生の値を保存せず、ハッシュだけを持つ（生の値は応答で 1 度だけ返す）
- 要件詳細 RD-54: DCR の redirect_uri は https・IAT が許した host・fragment と userinfo 無しのときだけ登録する
- 要件詳細 RD-55: DCR は IAT が許した grant だけを登録し、鍵の元（jwks か jwks_uri）の無い private_key_jwt の client を作らない
- 要件詳細 RD-56: post_logout_redirect_uri・initiate_login_uri は redirect_uri と同じ host の決まりで縛る
- 要件詳細 RD-58: jwks_uri の取得は https だけ・名前を解いた後の内部アドレスを断る・転送を追わない（SSRF）
- 要件詳細 RD-89: 使い捨ての IAT による登録は、IP ごとの回数の上限の内だけ
- 要件詳細 RD-98: DocumentStore::delete_doc_if_unchanged は、読んだ版が今の版と同じときだけ消す
- 要件詳細 RD-107: 一意性: credential id は 1 つのアカウントにだけ属し、client_id と IAT のハッシュは衝突したら登録しない
- 要件詳細 RD-118: 回数の上限（登録・復旧のメールは IP ごとに 1 時間 30 通・アドレスごとに 1 時間 5 通、DCR は IP ごとに 1 時間 5 回、CIBA の要求は client と login_hint ごとに 60 秒に 3 回）は、同じ保存先を使う台が何台あっても全体で 1 つ。同時に来ても上限を超えて通さない
- 要件詳細 RD-126: 保存先が答えないとき、回数の上限のある口（登録・復旧のメール、DCR、CIBA の要求）、一度きりの引き換え（認可コード・refresh token・CIBA）、ログインの途中の状態（interaction）の使用、access token の口は、どれも通さずに拒む
- 要件詳細 RD-153: DCR で private_key_jwt の client（ConfidentialKey）として登録した client は、PKCE・PAR・DPoP を必須にし、client_secret を出さない
- 要件詳細 RD-159: 回数の上限の記録に、メールのアドレスと IP をそのまま残さない
- 入口 1: API の道 `POST /oauth/register`
  - 認証の種類: `Initial Access Token（Bearer、一度きり）`
  - 条件: 管理者が発行した IAT を持つこと。期限内で、使い捨ての IAT は 1 度で消える。IAT の制約（profile・redirect の host など）の内の client だけ作れる。使い捨ての IAT は IP ごとの回数の上限が掛かる
  - 関係の決まり方: 呼ぶ時点では client が無いので、誰の列は匿名（IAT を持つ人）とした
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/oidc.rs:1208-1359、src/web/oidc.rs:1274、src/web/oidc.rs:1309、src/web/oidc.rs:1318-1335`

## A-052 client × 一覧
- 型: 一覧。処理: （無し）。元の名: admin/clients。経由: 全体
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-019（client の一覧）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）
- 約束: PRM-71（RD-71）
- 要件詳細 RD-71: 管理画面は管理者だけが開ける（未ログインはサインインへ、管理者でなければ 403）
- 入口 1: 管理画面の道 `GET /admin/clients`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:787-819`

## A-053 client × 取得
- 型: 取得。処理: （無し）。元の名: admin/clients/{client_id}。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-020（client の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）
- 約束: PRM-71（RD-71）
- 要件詳細 RD-71: 管理画面は管理者だけが開ける（未ログインはサインインへ、管理者でなければ 403）
- 入口 1: 管理画面の道 `GET /admin/clients/{client_id}`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:821-928`

## A-054 client × 失効させる
- 型: 動作。処理: 失効させる。元の名: admin/clients/revoke。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-020（client の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）
- 約束: PRM-24（RD-24）、PRM-70（RD-70）
- 要件詳細 RD-24: 管理者が client を失効させると、その client の登録が消える
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 入口 1: 管理画面の道 `POST /admin/clients/{client_id}/revoke`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1104-1124`
- 入口 2: 運用の道具（CLI） `revoke-client`
  - 確かめ方: 運用者が打つ
  - 根拠: `src/gcp.rs:415`

## A-055 client × 更新
- 型: 更新。処理: （無し）。元の名: post-logout・initiate-login。経由: 直接
- 権限: 匿名 断／利用者（自分の物） 該当しない／利用者（自分のでない物） 断／管理者（自分の物） 該当しない／管理者（自分のでない物） 可／RP（自分の物） 該当しない／RP（自分のでない物） 該当しない／仕組み 該当しない
- 断るときの見え方: 断る
- 画面: SC-020（client の詳しい画面）
- 外部システム: X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）
- 約束: PRM-56（RD-56）、PRM-70（RD-70）、PRM-97（RD-97）
- 要件詳細 RD-56: post_logout_redirect_uri・initiate_login_uri は redirect_uri と同じ host の決まりで縛る
- 要件詳細 RD-70: 管理画面の状態を変える要求は、自分の origin から来たものだけを通す（Origin、無ければ Referer）
- 要件詳細 RD-97: DocumentStore::set_doc_if_unchanged は、読んだ版が今の版と同じときだけ書く（古い版なら負けて false）
- 入口 1: 管理画面の道 `POST /admin/clients/{client_id}/post-logout`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。post_logout_redirect_uris を置き換える
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:946-1027`
- 入口 2: 管理画面の道 `POST /admin/clients/{client_id}/initiate-login`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin）。initiate_login_uri を置き換える
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）、src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）、src/web/admin.rs:1037-1102`

## A-067 client × 静的な client を移す
- 型: 動作。処理: 静的な client を移す。元の名: migrate-static-clients。経由: 全体
- 権限: 行なし（権限の列の誰にも道が無い。）
- 外部システム: X-02（Secret Manager）、X-03（Firestore）、X-04（GCP のメタデータサーバ）
- 記録する表: D-011 clients（確か）
- 注: 運用者が運用の道具（CLI）で打つだけ。権限の列は運用者を持たない
- 約束: なし
- 入口 1: 運用の道具（CLI） `migrate-static-clients`
  - 確かめ方: 運用者が打つ。コードに在る静的な client を Firestore の clients へ写す
  - 根拠: `src/gcp.rs:768`
