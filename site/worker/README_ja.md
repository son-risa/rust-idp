<!-- source: README.md@c2426f512110 -->
# docs.amate.ai の Worker

docs.amate.ai の道の頭ごとに、GitHub Pages の紹介サイトへ回す Cloudflare Worker。`/idp/` は `son-risa.github.io/rust-idp`、`/apple/` は `son-risa.github.io/amate-apple`（2026-12-07 に足した）、`/maynae/` は `son-risa.github.io/maynae`（2026-12-10 に足した）、`/amate/` は `son-risa.github.io/amate`（2026-12-16 に足した）、`/req-tools/` は `son-risa.github.io/req-tools`（2026-12-16 に足した）、`/vicara/` は `son-risa.github.io/vicara`（2026-12-17 に足した）。ほかの道はすべて `son-risa.github.io/docs-amate-ai`（トップの頁、2026-12-11 に足した）へ回し、知らない道にはその 404.html が返る。

- `worker.mjs`: Worker の本体。`SITES` の頭は、末尾の `/` が無いと 301 で付けた道へ送る（`/idp` は `/idp/` へ。`/apple`・`/maynae`・`/amate`・`/req-tools`・`/vicara` も同じ）。Pages が返す `/rust-idp/...` への転送は `/idp/...` に書き換える（`/amate-apple/...` は `/apple/...`、`/maynae/...` は `/maynae/...`、`/amate/...` は `/amate/...`、`/req-tools/...` は `/req-tools/...`、`/vicara/...` は `/vicara/...`）。足すときは `SITES` に 1 行足す。どれにも当たらない道は `ROOT` へ回し、`/` は 301 しない。GET と HEAD 以外は 405。
- `worker.test.mjs`: `node site/worker/worker.test.mjs` で回す。上流へは出ない。
- `deploy.sh`: 試験を回してから、Worker `docs-amate-ai` を上げる。`CLOUDFLARE_API_TOKEN` と `CLOUDFLARE_ACCOUNT_ID` が要る。

上げ方（macOS の keychain に鍵を入れてある Mac で）。鍵の値は画面に出さず、keychain から直に渡す:

```
CLOUDFLARE_API_TOKEN=$(security find-generic-password -s cloudflare-workers-token -w) \
CLOUDFLARE_ACCOUNT_ID=$(security find-generic-password -s cloudflare-account-id -w) \
bash site/worker/deploy.sh
```

`cloudflare-workers-token` は Workers のスクリプトの編集だけを許すトークン。DNS 用のトークンとは分けてある。

Cloudflare の側で一度だけ設定したもの（この repo からは変えない）:

- route `docs.amate.ai/*` → Worker `docs-amate-ai`
- DNS: `docs.amate.ai` の AAAA `100::`（proxied）。Worker だけで答えるための名前で、`*.amate.ai` の wildcard より優先される。

GitHub Pages の側は、それぞれの repo の `SITE_URL`（`https://docs.amate.ai/idp/`・`https://docs.amate.ai/apple/`・`https://docs.amate.ai/maynae/`・`https://docs.amate.ai/amate/`。req-tools はページに `https://docs.amate.ai/req-tools/` を手で書き、vicara は mkdocs.yml の `site_url` に書く）で canonical を合わせている。repo の変数か、変数が無いときはその repo の Pages の workflow に書いた既定の値を使う（amate は既定の値）。トップの docs-amate-ai は canonical を `https://docs.amate.ai/` にし、`/idp`・`/apple`・`/maynae`・`/amate`・`/req-tools`・`/vicara` の下には何も置かない（置いても Worker が製品の Pages へ回すので見えない）。

道に符号化した `/`・`\`（`%2f`・`%5c`）を含む要求は、上流へ渡さず 404 にする。
