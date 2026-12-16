<!-- source: security-testing.md@8ce00217a6e2 -->
# 自前のセキュリティ診断

外部の業者による Web の診断は受けない。代わりに、次の 2 つを自前で staging に当てる。どちらも本番には当てない。

**いまの状態: まだ CI に組んでいない。** この文書は計画で、組んだら「組み方」の節を実際の workflow の名に直す。

## 当てるもの

| 何を | いつ | 当てる先 |
|---|---|---|
| OWASP ZAP の baseline scan（受け身で見る。攻撃の要求は送らない） | 毎週 | staging |
| OWASP ZAP の API scan（API の定義に沿って要求を送る） | 毎週 | staging |
| OpenID Foundation の適合試験（conformance suite） | 版を出す前と、認可の流れを変える PR | staging |

- 認可の流れを変える PR: PAR・authorize・token・client の認証・DPoP・ログインと同意の画面（`src/web/oidc.rs`・`src/web/login.rs`・`src/grants.rs` とその周り）を変える PR。
- 適合試験は、`docs/development.md` の `fapi-1` / `fapi-2` の client のような、試験のために staging にだけ登録する client を使う。

## 組み方（計画）

- 当てる先は、`.github/workflows/load-test.yml` と同じく workflow の中で staging の URL に固定し、入力で変えられないようにする。
- ZAP: 週 1 の schedule と手で回す口を持つ workflow にする。API scan には API の定義（OpenAPI）が要るが、repo にはまだ無い。まず discovery・PAR・token などの外から呼ぶ口の定義を用意する。見つかった警告は、直すか、理由を書いて除く。
- 適合試験: suite を回すには、試験用の client の鍵と suite の設定が要る。版を出す前（tag を打つ前）に手で回し、認可の流れを変える PR では PR の確かめの欄に回した結果の URL を書く。CI で自動に回すかは、組んでから決める。
- 結果の記録: どの版・どの commit に当てたかを残す。

## 当てないもの

- 本番には、どちらも当てない。
- 負荷は別の workflow（`.github/workflows/load-test.yml`）で測る。
