<!-- source: README.md@8cab4c751c45 -->
# rust-idp の要件 7 覧

`index.html` は、rust-idp の要件を 7 つの一覧（物×処理×権限・画面・設定項目・外部システム・外部の物×処理・データモデル・手順）にした 1 枚の頁です。8f3fe0f のコードを読んで書きました。

## file

- `data/rows.json`: 物×処理×権限（ROWS）。子の行の `route` は `docs/routes.md` の経路と照らす
- `data/screens.json`: 画面一覧（SCREENS）と表との突き合わせ（CHECK）
- `data/settings.json`: 設定項目（ST・SCL・GN・GATE・OV・SP・UR）
- `data/external.json`: 外部システム（XS）・外部の物×処理（XOR）・一覧に載らない出口（XO）
- `data/dmodel.json`: データモデル（DMR）・操作から表への結び（OPDM）・表の使われ方（DMOP。横断の表だけは使う操作も書く）
- `data/steps.json`: 手順（TJ）
- `data/config.json`: 権限の列・凡例・頁の文
- `data/lists.json`: `assemble.ts` が上の 5 つからまとめたもの（手で直さない）
- `data/details.json`: 要件詳細（RD）。7 覧の行を細かく分けた、守るべき振る舞いの文を英語（`en`）と日本語（`ja`）で持つ。`from` は 7 覧の行の id と `formal/premises.json` の前提の id（同じ id が別のモデルにも在るものは `P-SIG(webauthn)` の形）。7 覧の行を 1 つも指さない件は `no_row` に理由を書く（上限 1 件。増やすときは `check.ts` の `NO_ROW_MAX` も直す）。番号は使い回さない
- `data/no_detail.json`: 要件詳細を付けないと決めた行（ND）。7 覧の行（手順の段を含む）か非機能要件の id と、付けない理由を英日（`ja`・`en`）で持つ。行は 7 覧からも頁からも消さず、頁の「要件詳細」の末尾に理由とともに並べる。結びの穴には数えない。その行を `from` に持つ要件詳細が在れば `check.ts` が赤にする。付けることにしたら、要件詳細を足す PR でここから外す
- `data/place_text.json`: 実装の在処の範囲の始まりと終わりの行の印。鍵は `道:行`、値は `line`（その行の前後の空白を除いた先頭 120 字）・`next`（次の行の同じもの）・`fn`（.rs だけ。直前の `impl` の行と `fn` の名）。.rs でない file では、数字の並び（`1.100.0` など）を伏せて比べる。`check.ts` がいまの file のその行と比べ、行がずれて別の行に当たれば赤にする。印が file の中で 2 行以上に当たる鍵も赤にするので、範囲の始まりを印の重ならない行に置く
- `data/nonfunctional.json`: 非機能要件リスト（NF）。要件 7 覧の外にある別の一覧で、7 覧の行にならない要件を、種類（`level` 水準・`list` 一覧・`assurance` 保証）、IPA の非機能要求グレード 2018 の項番（`ipa`）、英日の文、確かめ方（`verify`。`how` は `ci`・`test`・`manual`、`ref` は repo の file か `workflow の file#job`）、結び（`links`。7 覧の行・要件詳細・ほかの NF の id）で持つ。番号は使い回さない

## 結びは 1 か所に置く

両向きに読む結びは、元の file には片方の向きだけを書き、もう片方は `assemble.ts` が `lists.json` に導きます。導く向きを元の file に書くと、`assemble.ts` が 1 で終わります。

| 元の file に書く向き | 導く向き |
|---|---|
| 子の行 → 効く設定（`GATE`） | 設定 → 絞る子の行（`GPID`） |
| 外部の物×処理 → 操作（`XOR[].a_ops`） | 操作 → 外部システム（`OPEXT`）、外部システム → 操作（`XS[].parents`）、どの外部にも結ばない操作（`XO.unlinked_parents`） |
| 操作 → 記録する表（`OPDM`） | 表 → 使う操作（`DMOP` の `o`・`m`。横断の表は `OPDM` が名指さないので、`DMOP` に書く） |

どちらの向きを書くかは、次の順で決めます。

1. 片方がもう片方を粗くしたもの（例: 外部の物×処理の結びを外部システムへ寄せたもの）なら、細かい方を書く。粗い方は細かい方から作れるが、逆は作れない。
2. 細かさが同じなら、結びに付く値（確か・見込みなど）を持てる側に書く。
3. それでも決まらなければ、細かくて変わりやすい側から、粗くて安定した側を指す向きに書く（子の行・操作 → 設定・表）。code に経路や操作を足す PR が、足した行の 1 か所を書けば済む。要件詳細の `from` が行を指す向きとも同じ。

`lists.json` も元の file から作るまとめなので、CI（doc-drift の job と Pages の build）が `assemble.ts` を流し、差が出たら赤にします。

## 作り直し

データを直したら、repo の根で次を順に流します。頁の台本 `build.ts`（雛形は `page.html`）は公開の son-risa/req-tools に在り、`<req-tools>` はその置き場です。頁も QA の資料も、CI が固定している req-tools の commit（いまは 2c87e93）1 つで作ります。版を分けると、QA の資料の `source.json` に書く道具の hash が CI と違い、CI が赤になります。

```sh
node site/requirements/assemble.ts
node site/requirements/check.ts
node <req-tools>/build.ts --config site/requirements/data/config.json --lists site/requirements/data/lists.json --steps site/requirements/data/steps.json --out site/requirements
node <req-tools>/qa/generate.ts --data site/requirements/data --ledger .vicara/ledger --out requirements/qa --repo son-risa/rust-idp
node <req-tools>/facts.ts --config <req-tools>/systems/rust-idp/links.json --root . --ledger .vicara/ledger --repo son-risa/rust-idp --out requirements/facts.json
```

最後の行は、問いに答えるスキル（QA の資料）を repo の根の `requirements/qa/` に作り直します。台本は公開の son-risa/req-tools に在り、`<req-tools>` はその置き場です。版は CI（`.github/workflows/ci.yml`）が固定している commit に合わせます。7 覧と台帳（`.vicara/ledger/`）を変えた PR で流し、CI が `--check` で照らします。`requirements/qa/manual/` は人が書く場所で、台本は触りません（`manual/rules.md` は rust-idp だけの答え方の決めとして SKILL.md に入ります。資料の見出しと欄の名に合わせ、英語で書きます）。`data/config.json` の `page` は公開の頁の URL で、資料の各 ID に頁の行へのリンクが付きます。

facts の行は `requirements/facts.json` を作り直します。約束・試験・変異の的・覧ごとの行の数と、約束ごとの文です。ホーム（docs.amate.ai）は 7 覧の代わりにこの file を読みます。commit も日付も入れないので、変わるのは 7 覧・要件詳細・台帳を変えたときだけです。QA の資料と同じ PR で流し、CI が `--check` で照らします。

`requirements/fixed-questions.json` には、決まった質問と、正しい答えが拠る事実を手で書きます。CI は `node <req-tools>/qa/questions-check.ts --qa requirements/qa --questions requirements/fixed-questions.json` を流し、索引が各質問を案内する file にその事実が在るかを確かめます（AI には聞きません）。`requirements/qa/` の外に置くのは、スキル自身の file に入れないためです。repo のほかの file もまとめて渡す読み手（AMATE は、パックで道を除かない限りそうします）では、AI に渡りうるので、この質問で AI の答えを試す前に、そこで除きます。7 覧を変えて赤になったら、答えが変わるのが正しいかを確かめ、同じ PR で質問を直します。食い違いを見つけたら質問を足し、直したままに保ちます。

`check.ts` は、`docs/routes.md` の経路が子の行にちょうど 1 回ずつ在ること、7 覧の id の結びがすべて実在すること、要件詳細の id が重ならず英日の文が揃い `from` の行と前提が在ること、非機能要件の id・英日の文・IPA の項番の形・確かめ方の file と job・結びが在ること、要件詳細を付けない行の id が 7 覧の行か非機能要件に在り、英日の理由を持ち、その行を `from` に持つ要件詳細が無いこと、7 覧の元の file の `at`・`file`・`e`・`reader`・`tool` の欄に書いた実装の在処（根からの道、`:行` か `:行-行` を付け `, 行` で続けてよい。why・notes などの文の欄は見ない）の file が在り行がその file に収まることなどを確かめ、食い違えば 1 で終わります。経路を足したり消したりしたら、`data/rows.json` も同じ PR で直します。データモデルでは、実装の在処を在処の欄（結びの `at`・表の `at`・`notes_at` の note ごとの `at`）に根からの道で書き、`why`・`notes` などの文の欄には道を書きません。ほかの覧の文の欄にはまだ道が残っており、照らしていません。在処の照合は file と行の範囲に加えて、7 覧の元の file・`steps.json`・`config.json` の全部の欄（文の欄も）に書いた範囲の始まりと終わりの行の印を `data/place_text.json` と比べます（範囲の中に行を足すと、始まりは動かず終わりだけが別の行に当たるため。終わりの行は `}` のように重なりやすいので、印が file の中で 2 行以上に当たるかは始まりの行だけで見ます。終わりの印が 2 行以上に当たる範囲では、範囲の中に行を足しても、その範囲は赤にならないことがあります）。文の欄でも、file が無いときと行が file の外のときは赤です。行の中身が文と合うかは見ません（終わりの行だけが変えた塊に掛かる在処は、`--fix` が「動かさなかった」に出して 1 で終わります）。

src の行を足したり消したりした PR では、`node site/requirements/check.ts --fix` を走らせます（CI の赤の文面にも出ます）。`--fix` は、`origin/main` との merge-base（`--base <commit>` で変えられます）から今の作業木までの `git diff -U0` の行の写像で、base の src で印が合う在処の始まりと終わりを動かし、その鍵の印をいまの file から付け直します（始まりの行が動かなくても、終わりの行や次の行・`fn` の名が変わることがあるため）。書き換えるのは 7 覧の元の 5 つの file・`steps.json`・`config.json`・`index.html` の在処と `place_text.json` の鍵で、最後に `assemble.ts` を走らせ直します。範囲の始まりか終わりが変えた塊の中の行に掛かる在処（始まりの行が変わっても、同じ位置の印が覚えた印と合うときは除く。版の行の数字だけを上げた形）と、始まりと次の行の間に足した行のどれかが始まりの行と同じ字面の在処（足した塊の 1 行目を元の始まりと組んだ疑いがある）は動かさず、「動かさなかった」に出して 1 で終わるので、code を読んで在処を直し、`place_text.json` の印も手で直します。印を付け直した鍵は、前と今の印を「付け直した」に並べるので、在処の文と今の行が合うかを見比べます。diff の並べ方は、git の設定に左右されないよう `diff.indentHeuristic=true`・`diff.algorithm=myers` に固定しています。字面で探し直すことはしません（同じ字面の別の行に動かしてしまうため）。印だけを写し直すと、ずれた在処が緑になります。src の file を消したり縮めたりして在処が外れたら、7 覧の元の file も同じ PR で直します（CI の doc-drift の job でも照らします）。

PR では、CI が req-tools の `drift.ts --pr` も `.vicara/follow.json` の設定で流します。変えたコードのうち、変異の的で結んだ約束が同じ PR で変わっていない file を並べます。1 つでもあれば赤にします。試験の項目（`#[cfg(test)]` で始まる行から、その括弧が閉じるまで）だけの直しは見ません。動きが変わらない直しなら、commit 文に `No-Change: <file の道>: <10 字以上の理由>` と書きます。

## 結びの穴

req-tools の `links.ts` は、req-tools の側に置いたこの repo の設定（7 覧の file の道と欄の名前）を読み、7 覧の行から要件詳細・非機能要件・経路への結びを、要件詳細の `from` と非機能要件の `links` から毎回導き、覆いの穴を数えます。結びはどの file にも保存しません（両向きに書くとずれるため）。

- 7 覧の一覧ごとに、要件詳細が直接指す行・結ぶ操作（物×処理×権限の行）に要件詳細がある行・確かめ方の有る非機能要件（手だけのものを含む）が指す行・どれも無い行（穴）
  - 結ぶ操作: 画面は `ops`、設定は `GPID` と `GATE`、外部システムは `parents` と `OPEXT`、外部の物×処理は `a_ops`、データモデルは `DMOP` の確かな操作（`o`。見込みの `m` は数えない）、手順の段は `ops`
  - データモデルの行は表の名で数え、`D-xxx` で指したものも同じ行とみなす
- 7 覧に行の無い経路と、行はあるがその行に要件詳細の無い経路
- 確かめ方の無い非機能要件と、確かめ方が手だけの非機能要件
- `data/no_detail.json` に載せた行は穴に数えず、「要件詳細を付けないと決めた行」として別に出す

```sh
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root .            # Markdown
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root . --json     # 同じ中身を JSON で
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root . --places   # 実装の在処の照合
```

いまは数えるだけで、穴があっても 0 で終わります（7 覧の一覧が空のときや、要件詳細の from がどの一覧にも無いときは 1）。数えるのは req-tools の側の CI で、この repo の main を取り出して数えます（この repo の CI では数えません）。赤にするかは件数を見てから決めます。

紹介サイトへは、`site/build.sh` が Zensical の build の後に `index.html` を `site/public/requirements/index.html` へ写します。写すときに `details.ts` が要件詳細と要件詳細を付けない行を「要件詳細」の、`nonfunctional.ts` が非機能要件リストを「非機能要件」の切り替えとして足します（`index.html` そのものには入れません）。英語の nav の Requirements (Japanese) と日本語の nav の 要件一覧 がここを指します。

頁には秘密・人の名前・メールアドレス・本番の client の id と名前を入れません。
