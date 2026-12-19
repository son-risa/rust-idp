<!-- source: security-testing.md@8ce00217a6e2 -->
# 自前のセキュリティ診断

外部の業者による Web の診断は受けない。代わりに、次の 2 つを自前で staging に当てる。どちらも本番には当てない。

**いまの状態：** ZAP の baseline と適合試験は、公開の [son-risa/req-tools](https://github.com/son-risa/req-tools)（`systems/rust-idp/`）で走る。秘密を使い staging に当てるので、rust-idp 自身の CI の外に置く。わかっている赤とまだ開いている警告も、そこで公開する。ZAP の API scan はまだ組んでいない。

## 当てるもの

| 何を | いつ | 当てる先 | どこで |
|---|---|---|---|
| OWASP ZAP の baseline scan（受け身で見る。攻撃の要求は送らない） | 毎週（火曜 3 時）と、手で | staging | req-tools の `.github/workflows/rust-idp-zap.yml`。決まりは `systems/rust-idp/zap/rules.tsv` |
| OWASP ZAP の API scan（API の定義に沿って要求を送る） | まだ組んでいない | staging | |
| OpenID Foundation の適合試験（FAPI 2.0） | 毎週（火曜 4 時）。版を出す前と、認可の流れを変える PR では手で | staging | req-tools の `.github/workflows/rust-idp-conformance.yml`。わかっている赤は `systems/rust-idp/conformance/expected.json` |

- 認可の流れを変える PR：PAR・authorize・token・client の認証・DPoP・ログインと同意の画面（`src/web/oidc.rs`・`src/web/login.rs`・`src/grants.rs` とその周り）を変える PR。変更が staging に入ってから適合試験の workflow を手で（`workflow_dispatch`）回し、その run の URL を PR の確かめの欄に書く。
- 適合試験は、`docs/development.md` の `fapi-1` / `fapi-2` の client のような、試験のために staging にだけ登録する client を使う。suite の token と試験用の passkey は req-tools の Actions の secrets にあり、fork からの PR では走らない。

## 組み方

- 当てる先は、`.github/workflows/load-test.yml` と同じく、各 workflow の中で staging の URL に固定し、入力で変えられないようにしてある。
- ZAP：見つかった警告は、直すか、理由を書いて `rules.tsv` で WARN のまま残す。まだ開いている警告は Content-Security-Policy と Cross-Origin-Opener-Policy の項目。req-tools の `systems/rust-idp/README.md` を見る。
- ZAP の API scan には API の定義（OpenAPI）が要るが、repo にはまだ無い。まず discovery・PAR・token などの外から呼ぶ口の定義を用意する。
- 適合試験：`expected.json` に無い結果が出たら、run は赤になる。各 run の結果は artifact として 30 日残る。

## 当てないもの

- 本番には、どちらも当てない。
- 負荷は別の workflow（`.github/workflows/load-test.yml`）で測る。
