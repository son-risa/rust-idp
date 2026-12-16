# Legend (a copy of the legend on the rust-idp seven-lists page)

## Permission columns

- **匿名**: サインインしていない人、または IAT・メールの token だけを持つ人の権限です。物との関係では分けず 1 列です。
- **利用者** (columns split by relation to the object): passkey でサインインした利用者が、ブラウザやアプリから操作するときの権限です。
- **管理者** (columns split by relation to the object): admins に載った利用者の権限です。利用者の道では利用者と同じ値で、管理画面の道だけが違います。
- **RP** (columns split by relation to the object): client（RP・RS）が client 認証か access token で呼ぶときの権限です。
- **仕組み**: 内部のきっかけで本体が操作するときの権限です。物との関係では分けず 1 列です。

## Relations to the object

- **自分の物** (自): その物の持ち主・宛先が自分（RP なら自分の client に出た物）
- **自分のでない物** (他): その物の持ち主・宛先が自分でない、または持ち主の無い物

## Permission marks

- 可: can
- 条件つき: can when the conditions are met (the conditions are on the entry line)
- 断: cannot (the entry exists but refuses)
- 口無し: cannot (this actor has no path to the entry)
- 該当しない: does not apply to this actor
- 未確認: not checked yet. This does not mean "cannot"
- 入口で違う: differs by entry. Read the entry lines
- Permissions: no row: the permission table has no row for the operation (no cell in any column). For example, it runs on an internal trigger, or only an operations tool runs it. The text in parentheses and the note give the reason

## Entry fields

- **認証の種類**
- **条件**
- **関係の決まり方**
- **確かめ方**
- **根拠**
- **疑い・残り**

## Screen terms

- **画面**: 開いて見る 1 枚の画面です。
- **メニュー**: 画面の中の項目 1 つです。ナビの項目・ボタン・一覧の行のリンクなど、押すと別の画面を開くか操作を呼びます。
- **画面でない面**: 画面の外で人に届く文です。rust-idp ではメールの本文です。
- **リンクで直接開く**: メニューの行が無く、メールのリンクや送り返しで開く画面です。
- **面の入口**: その面の一番外側の枠です。木の根に置いています。
- **移る**: 押すと別の画面へ移ります。
- **操作**: 押すと本体の操作が動きます。
- **画面の中だけ**: 押しても本体への要求を出さないメニューです。
- **表に無い**: 押すと本体が動くのに、表にその操作の行がありません。

## obj_legend

日本語の名（括弧の中の名）。括弧の中は、その物を指す道の名か、コードの中の名です。

## table_note

出所: rust-idp の 8f3fe0f のコードを読んで書いた（docs/routes.md の 82 経路を子の行にちょうど 1 回ずつ載せた）。表の外の門: 管理画面の状態を変える POST は自分の origin から来たものだけを通す（admin_same_origin、src/web/mod.rs:550-563）。LEGACY_HOSTS の Host の要求は AASA を除いて ORIGIN へ送り返す。すべての応答に security headers を付ける。運用者は権限の列に入れず、運用の道具（CLI）の子の行は why に「運用者が打つ」と書いた。

## st_name

名の頭は、設定がどこに在るかを表します。

- **env:**: 環境変数
- **deploy:**: 配備の形（OS・言語の版・動かし方）

## st_kind

設定が何に効くかで分けています。

- **core**: rust-idp 本体の振る舞い（issuer の道・入口を開くか・ログの擬似化など）
- **infra**: 本体を動かす土台（待ち受けの port・ログの深さ・配備の形）
- **connect**: つなぎ先（Firestore・KMS・Resend・FAPI の試験の client の鍵など）

## st_scope

括弧の外は設定が効く広さ、括弧の中は変えられる人です。rust-idp の設定はすべて配備全体で、運用者が env を直して立て直します。

## x_kind

- **外部の相手**: rust-idp の外のサービス（FCM・Resend・RP の jwks_uri・FIDO の MDS）
- **基盤**: rust-idp を動かす土台（Cloud Run・Firestore・KMS・Secret Manager・メタデータサーバ）

## x_auth

認証の形です。

- **OAuth**: Cloud Run のサービスアカウントの access token で呼ぶ
- **鍵**: API 鍵
- **なし**: 認証しない

## x_parents

このシステムを呼ぶ、物×処理×権限の表の操作です。id を押すと表のその行へ移ります。

## xo_lead

rust-idp が外部の相手と基盤の何を読み・作り・消すかと、それを誰の権限で行うかの表です。1 行は外部の物 1 つと処理 1 つの組です。答えるのは rust-idp が外部に何をするかで、外部のサービスの中の動きは扱いません。

## xo_dest

結果が入る rust-idp の物と、そこで誰に見えるかです。入らないものは「入らない」と書きます。

## steps_lead

「〜できるようにするには、誰に何を頼み、自分は何を順にするか」に答える一覧です。目的（T-00 の形）ごとに段（T-00-1 の形）を並べ、段ごとに 6 覧の行を名指します。どの段も本番では通しておらず、コードと画面の案内文から組みました。運用者は権限の列を持たないので、運用者の段は操作を名指しません。

## dm_lead

rust-idp の Firestore のコレクションと、コレクションどうしのつながりの一覧です。gcp の feature 無しで build した binary は、同じコレクションをメモリに置きます。1 行はコレクション 1 つで、id（D-001 の形）はほかの一覧から指すための番号です。Firestore には目録が無いので、コードが渡すコレクションの名を洗って 25 行にし、環境変数から積む静的な client を外の物として 1 行足しました。

## dm_table

Firestore のコレクションの名です。コードの名のまま載せています。

## dm_kind

- **コレクション**: Firestore のコレクション（サブコレクションは無い）
- **外の物**: Firestore に無いが、id が指す相手（環境変数から積む静的な client）

## dm_use

このコレクションを読む・書く、物×処理×権限の表の操作の id です。押すとその行へ移ります。

- **実線の札**: 入口からコレクションに触る関数まで、コードで辿れた
- **点線の札**: 名前が合うだけ、または helper が 3 段以上
- **横断**: 監査・管理者の名簿・一度きりの印。多くの操作が通るので札にしない

## Promises

"From rows" and "Requirement detail" may show numbers from outside the seven lists (for example numbers starting with P-). They belong to other documents in the system repo and are not in this folder.

"Promises" on a row lists the promises in the ledger that came from that row (active only). The number in parentheses is the requirement detail the promise guards. Tests keep promises. Whether mutation tests checked them is not written in this folder. "none" means the row has no promise. One row can carry several promises, each guarding a different behavior.
