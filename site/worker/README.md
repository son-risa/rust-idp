# The docs.amate.ai Worker

A Cloudflare Worker that sends each path prefix of docs.amate.ai to a GitHub Pages site. `/idp/` goes to `son-risa.github.io/rust-idp`, `/apple/` to `son-risa.github.io/amate-apple` (added 2026-12-07), `/maynae/` to `son-risa.github.io/maynae` (added 2026-12-10), `/amate/` to `son-risa.github.io/amate` (added 2026-12-16), `/req-tools/` to `son-risa.github.io/req-tools` (added 2026-12-16), and `/vicara/` to `son-risa.github.io/vicara` (added 2026-12-17). Every other path goes to `son-risa.github.io/docs-amate-ai` (the top page, added 2026-12-11), and an unknown path gets its 404.html.

- `worker.mjs`: the Worker itself. Each prefix in `SITES` without its trailing slash redirects with 301 (`/idp` to `/idp/`, and the same for `/apple`, `/maynae`, `/amate`, `/req-tools` and `/vicara`). Redirects that Pages returns to `/rust-idp/...` are rewritten to `/idp/...` (`/amate-apple/...` to `/apple/...`, `/maynae/...` to `/maynae/...`, `/amate/...` to `/amate/...`, `/req-tools/...` to `/req-tools/...`, `/vicara/...` to `/vicara/...`). To add a site, add one line to `SITES`. A path that matches none goes to `ROOT`, and `/` is not redirected. Methods other than GET and HEAD get 405.
- `worker.test.mjs`: run with `node site/worker/worker.test.mjs`. It makes no upstream requests.
- `deploy.sh`: runs the tests, then deploys the Worker `docs-amate-ai`. Needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.

How to deploy (on a Mac whose macOS keychain holds the keys). The key values are never shown on screen; they are passed straight from the keychain:

```
CLOUDFLARE_API_TOKEN=$(security find-generic-password -s cloudflare-workers-token -w) \
CLOUDFLARE_ACCOUNT_ID=$(security find-generic-password -s cloudflare-account-id -w) \
bash site/worker/deploy.sh
```

`cloudflare-workers-token` is a token that may only edit Workers scripts. It is separate from the DNS token.

Set once on the Cloudflare side (not changed from this repo):

- route `docs.amate.ai/*` → Worker `docs-amate-ai`
- DNS: AAAA `100::` for `docs.amate.ai` (proxied). A name answered only by the Worker; it takes precedence over the `*.amate.ai` wildcard.

On the GitHub Pages side, each repo's `SITE_URL` (`https://docs.amate.ai/idp/`, `https://docs.amate.ai/apple/`, `https://docs.amate.ai/maynae/`, `https://docs.amate.ai/amate/`; req-tools writes `https://docs.amate.ai/req-tools/` in its pages by hand, and vicara sets `site_url` in its mkdocs.yml) sets the canonical URL: a repo variable, or the default written in that repo's Pages workflow when no variable is set (amate uses the default). The top site, docs-amate-ai, uses `https://docs.amate.ai/` as its canonical and puts nothing under `/idp`, `/apple`, `/maynae`, `/amate`, `/req-tools` or `/vicara` (anything put there would not be seen, because the Worker sends those paths to the product's Pages).

A request whose path contains an encoded `/` or `\` (`%2f`, `%5c`) is not passed upstream; it gets 404.
