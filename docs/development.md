# Development notes

Notes on development and deployment, moved out of the README when the README became a short entry point.

## Running locally

```sh
ADDR=127.0.0.1:8099 cargo run                                     # without gcp: in-memory storage, a temporary signing key per start, mail goes to the log
FIRESTORE_EMULATOR_HOST=127.0.0.1:8180 cargo run --features gcp   # only Firestore goes to the emulator
```

KMS and Secret Manager are enabled only when `K_SERVICE` (set by Cloud Run) is present. Resend is used locally too when a start that uses Firestore has both `RESEND_API_KEY` and `MAIL_FROM`. If either is missing, mail goes to the log.

### Running the FIDO2 conformance tool locally

```sh
ADDR=127.0.0.1:8099 FIDO_RP_ID=localhost FIDO_ORIGIN=http://localhost:8099 \
  FIDO_CONFORMANCE_ENABLED=1 cargo run
# put http://localhost:8099/fido in the tool's Server URL
```

## Tests

```sh
cargo test                                  # without gcp (tests that use the fake Firestore are left out)
cargo test --features gcp                   # same build as production: every test
PROPTEST_CASES=30000 cargo test fuzz_tests  # heavy fuzzing
```

## List of drift between the site text and the code

```sh
python3 scripts/doc-drift.py
```

`site/doc-sources.json` lists, for each site page (one entry per pair of same-named md files in `site/en` and `site/ja`), the code paths the page describes. For each page the script takes as its base the newer of two points: the last commit of the older of the en and ja files, and `reviewed`. It then lists the commits that changed those paths after the base. On a PR, the CI job `doc-drift` shows the same list in the Summary.

- A page in the list does not stop CI. CI stops (exits 1) when a page is missing from `doc-sources.json`, when a path does not exist, or when `reviewed` cannot be resolved as a commit. When you add a page, add it to `doc-sources.json` in the same PR.
- For a page in the list, read the listed commits; if the text has gone stale, fix both en and ja.
- If you read them and nothing needs fixing, move the page's `reviewed` to the sha of the commit you read up to.
- The `doc-drift` job also checks the source places of the seven requirement lists (the `src/...:line` written in the data under `site/requirements`), and this check is red and stops. In a PR that adds or removes lines in src, run `node site/requirements/check.ts --fix` to move the places to the current lines, then fix what is still red by hand (`site/requirements/README.md`).

## Static clients

| client_id | Authentication | Use |
|---|---|---|
| `demo-rp` | public + PKCE + DPoP | the built-in demo RP |
| `ciba-rp` | client_secret_basic | CIBA Consumption Device |
| `fapi-1` / `fapi-2` | private_key_jwt + PAR + PKCE + DPoP | FAPI 2.0 conformance tests. Registered only when the env (`FAPI1_*`, `FAPI2_*`) is set. Staging only |
| `dcr-*` | private_key_jwt and others | clients registered by DCR (stored in Firestore) |

## Deployment (Cloud Run)

- The steps are in `scripts/` and `.github/workflows/`.
- Redeploying keeps Cloud Run's env and secret bindings.
- The issuer's custom domain is bound directly with a Cloud Run domain mapping. Protected resource servers are separate services.
- The signing key and Firestore are used through the runtime service account (`cloudkms.signerVerifier` and `datastore.user`).
