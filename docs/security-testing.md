# In-house security testing

We do not buy a web security assessment from an outside vendor. Instead we run the two kinds of test below ourselves, against staging. Neither is run against production.

**Status: not yet in CI.** This document is a plan. Once it is built, the "How it is built" section will be changed to name the real workflows.

## What we run

| What | When | Against |
|---|---|---|
| OWASP ZAP baseline scan (passive: it watches and sends no attack requests) | weekly | staging |
| OWASP ZAP API scan (sends requests following the API definition) | weekly | staging |
| OpenID Foundation conformance suite | before a release, and on a PR that changes the authorization flow | staging |

- A PR that changes the authorization flow: one that changes PAR, authorize, token, client authentication, DPoP, or the login and consent screens (`src/web/oidc.rs`, `src/web/login.rs`, `src/grants.rs` and the code around them).
- The conformance suite uses clients registered on staging only for the tests, such as `fapi-1` / `fapi-2` in `docs/development.md`.

## How it is built (plan)

- As in `.github/workflows/load-test.yml`, the target is fixed to the staging URL inside the workflow and cannot be changed by an input.
- ZAP: a workflow with a weekly schedule and a manual trigger. The API scan needs an API definition (OpenAPI), which the repo does not have yet. First write definitions for the endpoints called from outside: discovery, PAR, token and so on. Each warning found is either fixed or excluded with a written reason.
- Conformance suite: running it needs the test clients' keys and the suite's configuration. Run it by hand before a release (before tagging), and on a PR that changes the authorization flow, put the URL of the run's result in the PR's checks section. Whether to run it automatically in CI is decided after it is built.
- Records: keep which version and which commit each run was against.

## What we do not run

- Neither is run against production.
- Load is measured by a separate workflow (`.github/workflows/load-test.yml`).
