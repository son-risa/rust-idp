# Non-functional requirements

## NF-1 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-1
- Text: Runs 24 hours a day with no planned downtime. A new version is deployed as a new revision with no traffic, checked, and only then given the traffic, so deploying does not stop the service.
- Promises: none

## NF-2 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-2
- Text: Target, not a contractual guarantee: the sign-in, authorization and token endpoints answer 99.9% of the time each month. When the store or the signing key does not answer, they refuse rather than answer wrongly (that time counts as downtime).
- Promises: none

## NF-3 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-3
- Text: Any instance can answer any request. When an instance stops, sign-ins in progress, sessions and tokens stay in the store, and a new instance started by Cloud Run carries on.
- Promises: none

## NF-4 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-4
- Text: Target, not a contractual guarantee: if the store is damaged, at most one hour of data is lost, and every function is back within four hours.
- Promises: none

## NF-5 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-5
- Text: The production and staging Firestore databases have point-in-time recovery (7 days, taken continuously and automatically while running) and delete protection. To restore, the contents at a chosen time are cloned into a database with a new name and FIRESTORE_DATABASE_ID is pointed at it. No outside data is used to restore. Any minute can be restored. This is for recovering from failures and mistaken operations, not for long-term archiving.
- Promises: none

## NF-6 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-6
- Text: About 30 people in one organization, and a few relying parties of that organization, use it. One instance handles 30 people signing in at once, and the service scales from 0 to 3 instances. No growth is planned; this is reviewed when users exceed a few dozen. It scales by the number of instances, not by the resources inside one. There is no degraded mode that drops functions under heavy load.
- Promises: none

## NF-7 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-7
- Text: Target, not a contractual guarantee: with 30 people at once, 95% of PAR, authorize and token responses take 300 ms or less and 99% take 1 second or less (cold starts excluded). An idle service answers its first request (cold start) within 3 seconds.
- Promises: none

## NF-8 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-8
- Text: Records expire by type (sign-in in progress: 1 hour, access token: 15 minutes, session: 7 days, refresh token: 14 days). Expired records are never read and are removed by the sweep or by the store's TTL. The audit log has no expiry and is kept. Records are not moved to a separate archive.
- Promises: none

## NF-9 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-9
- Text: Endpoints that outsiders can call repeatedly (signup and recovery mail, DCR, CIBA requests) are throttled by one rate limit shared across instances. The service stops at 3 instances, so a surge of requests cannot raise the instance cost without limit.
- Promises: none

## NF-10 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-10
- Text: All outside traffic is HTTPS, HTML responses carry HSTS and cookies are Secure. Stored data is encrypted by the platform. Client secrets and initial access tokens are kept only as hashes, and signing keys never leave KMS.
- Promises: none

## NF-11 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-11
- Text: One deployment serves one organization and names exactly one issuer. To serve several organizations, run one deployment per organization.
- Promises: none

## NF-12 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-12
- Text: At this scale (NF-6) it runs almost entirely within the Google Cloud free tier. Firestore TTL deletes and PITR storage have no free tier, so a small bill still comes. No instance is kept running (minimum 0 instances).
- Promises: none

## NF-13 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-13
- Text: A change merged to main is tested and deployed to staging automatically, and moves to production only after a person approves. The previous production version is kept so it can be restored at once. Old images and revisions are cleaned up automatically on each deployment, and a script switches production back to the previous version.
- Promises: none

## NF-14 (level)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-14
- Text: The events in NF-17 are watched with threshold alerts. The thresholds and where alerts are sent are not public. Alerts are set on log-based metrics built from Cloud Logging records.
- Promises: none

## NF-15 (list)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-15
- Text: Specifications followed: OpenID Connect Core and Discovery, the authorization code flow with PKCE (S256), PAR, DPoP, token revocation and introspection, dynamic client registration, CIBA (poll mode), RP-initiated logout, and WebAuthn passkeys.
- Promises: none

## NF-16 (list)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-16
- Text: Languages: screens and mail are in English and Japanese, chosen from the browser's language preference.
- Promises: none

## NF-17 (list)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-17
- Text: Events watched: client authentication failures, sign-in failures, signing failures, 5xx responses, DCR registrations and the volume of tokens issued. They are written as structured logs with the sub pseudonymized.
- Promises: none

## NF-18 (list)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-18
- Text: Environments: local (in-memory store or the Firestore emulator), staging (its own database and key ring, and every version goes here first), and production.
- Promises: none

## NF-19 (list)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-19
- Text: Documents: the website (getting started, use cases, verification and the requirements lists, in English and Japanese) and the operations and development notes in docs/ in the repository.
- Promises: none

## NF-20 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-20
- Text: The tests and guard points named by the list of formal verification premises (formal/premises.json) exist in the code.
- Promises: none

## NF-21 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-21
- Text: The Tamarin models prove as recorded in formal/expected.tsv, and the Kani harnesses pass as listed in formal/kani-harnesses.txt.
- Promises: none

## NF-22 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-22
- Text: Dependencies are checked for known vulnerabilities, licences (permissive only), duplicates and sources. An advisory without a fixed version is ignored only with a reason and an upgrade date written in deny.toml.
- Promises: none

## NF-23 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-23
- Text: The FIDO Alliance server conformance tool is run against the /fido surface, and the OpenID Foundation FAPI 2.0 tests against FAPI 2.0-shaped clients, as development checks. No certification has been obtained.
- Promises: none

## NF-24 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-24
- Text: Formatting, lint (no warnings allowed) and tests pass in all three builds: without gcp, with gcp and with sqlite. The tests include property-based fuzzing.
- Promises: none

## NF-25 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-25
- Text: Build inputs are pinned (Cargo.lock used with --locked, the toolchain version, Actions by commit SHA, the site tools by hash). Changes go in through pull requests that pass CI.
- Promises: none

## NF-26 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-26
- Text: The threat model and its assumptions are written down (security-ladder, zero-trust-assessment, crypto-assumptions, verification-map) and reviewed by every change that touches them. Code changed after the site text describing it is listed on every pull request.
- Promises: none

## NF-27 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-27
- Text: The procedure for restoring Firestore with PITR is written down and practised on staging once a year. Cloning has been practised; pointing the service at the clone has not been practised yet.
- Promises: none

## NF-28 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-28
- Text: Behaviour when the store does not answer, refuses or is slow, with two instances, and when instances are replaced, is checked by tests.
- Promises: none

## NF-29 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-29
- Text: Every store implementation (memory, Firestore, SQLite) passes the same contract tests. A PostgreSQL implementation for moving off Firestore will be held to the same tests.
- Promises: none

## NF-30 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-30
- Text: NF-6 and NF-7 are measured by running the staging load-test workflow by hand. It covers the steps before sign-in (discovery, jwks, PAR, authorize and token error responses) and is never run against production.
- Promises: none

## NF-31 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-31
- Text: In place of a web assessment by an outside vendor, the service is tested in house: an OWASP ZAP baseline scan is run against staging every week, and the OpenID Foundation conformance suite is run against staging every week and also by hand before each release and on pull requests that change the authorization flow. Neither is run against production. Both run in the public son-risa/req-tools, which also publishes their known failures and open warnings; a ZAP API scan is not built yet (docs/security-testing.md).
- Promises: none

## NF-32 (assurance)
- Page: https://docs.amate.ai/idp/requirements/#nf-NF-32
- Text: Whether the tests notice broken code is measured by the mutation workflow, which runs after every push to main. It breaks the code at every target listed in the ledger, one at a time, and checks that the tests named for that target fail. It runs on GitHub's machines and touches neither staging nor production.
- Promises: none
