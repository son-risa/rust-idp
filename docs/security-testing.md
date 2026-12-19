# In-house security testing

We do not buy a web security assessment from an outside vendor. Instead we run the two kinds of test below ourselves, against staging. Neither is run against production.

**Status:** the ZAP baseline scan and the conformance suite run in the public [son-risa/req-tools](https://github.com/son-risa/req-tools) (`systems/rust-idp/`), outside rust-idp's own CI: both reach staging, and the conformance suite needs secrets. Their known failures and open warnings are published there. The ZAP API scan is not built yet.

## What we run

| What | When | Against | Where |
|---|---|---|---|
| OWASP ZAP baseline scan (passive: it watches and sends no attack requests) | weekly (Tuesday 03:00 JST), and by hand | staging | req-tools `.github/workflows/rust-idp-zap.yml`, rules in `systems/rust-idp/zap/rules.tsv` |
| OWASP ZAP API scan (sends requests following the API definition) | not built yet | staging | |
| OpenID Foundation conformance suite (FAPI 2.0) | weekly (Tuesday 04:00 JST); by hand before a release and on a PR that changes the authorization flow | staging | req-tools `.github/workflows/rust-idp-conformance.yml`, known failures in `systems/rust-idp/conformance/expected.json` |

- A PR that changes the authorization flow: one that changes PAR, authorize, token, client authentication, DPoP, or the login and consent screens (`src/web/oidc.rs`, `src/web/login.rs`, `src/grants.rs` and the code around them). Such a PR reaches staging only when it is merged to main (`.github/workflows/deploy.yml`). Run the conformance workflow by hand (`workflow_dispatch`) after that deploy and before approving the production deploy, and put the URL of the run in a comment on the merged PR.
- The conformance suite uses clients registered on staging only for the tests, such as `fapi-1` / `fapi-2` in `docs/development.md`. Its token and the test passkey are Actions secrets of req-tools; pull requests from forks do not run it.

## How it is built

- The target is fixed to staging and cannot be changed by an input: the ZAP workflow fixes the host and checks each seed URL, and the conformance suite runs the test plan and host named in `expected.json`.
- ZAP: each warning is either fixed or kept as WARN with a written reason in `rules.tsv`. The open warnings are the Content-Security-Policy and Cross-Origin-Opener-Policy items; see `systems/rust-idp/README.md` in req-tools.
- The ZAP API scan needs an API definition (OpenAPI), which the repo does not have yet. First write definitions for the endpoints called from outside: discovery, PAR, token and so on.
- Conformance suite: a failure not listed in `expected.json`, or a test that does not finish, turns the run red. A new warning is reported in the run's summary but does not turn it red. Each run's results are kept as an artifact for 30 days (ZAP's report for 14 days).
- Not built yet: a record, kept with each run, of which version and commit of rust-idp it was against. Until then the conformance evidence on the site stays "being prepared".

## What we do not run

- Neither is run against production.
- Load is measured by a separate workflow (`.github/workflows/load-test.yml`).
