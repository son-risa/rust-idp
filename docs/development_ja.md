<!-- source: development.md@127a9a669e80 -->
# 開発の覚え書き

README を短い入口にしたときに、README から移した開発と配備の覚え書き。

## 手元で動かす

```sh
ADDR=127.0.0.1:8099 cargo run                                     # gcp 無し。メモリの保存先、起動ごとの一時の署名鍵、メールはログへ
FIRESTORE_EMULATOR_HOST=127.0.0.1:8180 cargo run --features gcp   # Firestore だけエミュレータへ
```

KMS と Secret Manager は、`K_SERVICE`（Cloud Run が設定する）があるときだけ有効になる。Resend は、Firestore を使う起動で `RESEND_API_KEY` と `MAIL_FROM` が両方あれば手元でも使う。どちらかが無ければ、メールはログに出る。

### FIDO2 の適合試験の道具を手元で当てる

```sh
ADDR=127.0.0.1:8099 FIDO_RP_ID=localhost FIDO_ORIGIN=http://localhost:8099 \
  FIDO_CONFORMANCE_ENABLED=1 cargo run
# 道具の Server URL に http://localhost:8099/fido を入れる
```

## 試験

```sh
cargo test                                  # gcp 無し（fake Firestore を使う試験は除く）
cargo test --features gcp                   # 本番と同じ構成。全部の試験
PROPTEST_CASES=30000 cargo test fuzz_tests  # 重いファジング
```

## サイトの文とコードのずれの一覧

```sh
python3 scripts/doc-drift.py
```

`site/doc-sources.json` に、サイトの頁（`site/en` と `site/ja` の同じ名前の md を 1 件）ごとに、その頁が説明しているコードの道を並べている。script は頁ごとに、en と ja のうち古い方の最後の commit と `reviewed` の新しい方を基準にし、その後に道を変えた commit を並べる。PR では CI の `doc-drift` の job が同じものを Summary に出す。

- 一覧に出ても CI は止まらない。止まる（1 で終わる）のは、`doc-sources.json` に無い頁があるとき、実在しない道を指すとき、`reviewed` が commit として引けないとき。頁を足したら、同じ PR で `doc-sources.json` にも足す。
- 一覧に出た頁は、並んだ commit を読んで、文が古くなっていれば en と ja の両方を直す。
- 読んで、直す所が無ければ、その頁の `reviewed` を読んだ時点の commit の sha に進める。
- `doc-drift` の job は、要件 7 覧の在処（`site/requirements` の data に書いた `src/...:行`）も照らし、こちらは赤で止まる。src の行を足したり消したりした PR では、`node site/requirements/check.ts --fix` を走らせて在処を今の行へ動かし、残った赤を手で直す（`site/requirements/README.md`）。

## 静的な client

| client_id | 認証 | 用途 |
|---|---|---|
| `demo-rp` | public + PKCE + DPoP | 内蔵の試しの RP |
| `ciba-rp` | client_secret_basic | CIBA の Consumption Device |
| `fapi-1` / `fapi-2` | private_key_jwt + PAR + PKCE + DPoP | FAPI 2.0 の適合試験。env（`FAPI1_*`・`FAPI2_*`）を入れたときだけ登録する。staging だけ |
| `dcr-*` | private_key_jwt など | DCR で登録した client（Firestore に保存） |

## 配備（Cloud Run）

- 手順は `scripts/` と `.github/workflows/` にある。
- 再デプロイしても、Cloud Run の env と secret の割り当ては保たれる。
- issuer の独自ドメインは Cloud Run のドメインの割り当てで直に結ぶ。保護するリソースサーバは別のサービスに分ける。
- 署名鍵と Firestore は、実行用のサービスアカウント（`cloudkms.signerVerifier` と `datastore.user`）で使う。
