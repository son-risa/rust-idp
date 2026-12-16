# Zero Trust self-assessment + list of premises (Phase0)

A **self-assessment** of rust-idp against the framework of Anthropic's "[Zero Trust for AI Agents](https://claude.com/blog/zero-trust-for-ai-agents)" (2026-05, 36 pages), and a **list of the load-bearing conditions** that rust-idp assumes for its security.

It combines two purposes in one:
1. **Making premises explicit** (the real goal of this project) = bring out "what must hold" for rust-idp's security to be guaranteed, and from that **derive the operational requirements needed**.
2. **Zero Trust self-assessment** = for each control of the framework, honestly list how far rust-idp covers it and at which verification layer.

> **This is a self-assessment, not third-party assurance.** A ✓ in the tables below means "verified **at that layer**"; it does **not** mean "the whole of rust-idp's code has been proved correct". In particular, L1 (Tamarin) verifies only a *model*, and L3 (Kani) verifies only *a very small number of pure predicates*. The broad code↔model gap is **unverified** (always read [the GAP section](#4-gap-what-is-not-verified)).

> **Update (2026-06-12): progress since Phase0.** After this Phase0 assessment, we made vulnerability fixes, production rollouts and detection wiring.
> - **#41 DPoP refresh binding**: refresh tokens are bound to the DPoP key (blocks rebinding a stolen RT to a different key, RFC 9449 §5). Rolled out to production.
> - **B-4 reuse detection + family revocation**: detects re-presentation of a consumed RT and revokes the whole family (OAuth Security BCP). `event=refresh_reuse_detected` is **wired to a dedicated alert**.
> - **B-5 offline_access policy**: no refresh is issued to unbound public clients (closed at issuance).
> - **B-6 jwks_uri**: supports key rotation for private_key_jwt (`JwksResolver`; SSRF guarded by https-only).
> - **Deployment migration**: the production OP is the Cloud Run service **`rust-op`** (the old `api` function was deleted; renamed to `rust-idp` in 2026-11). The resource server **frog-crud-api** (api.sonrisa.co.jp) is a private_key_jwt client registered via DCR, and does introspection + mandate consumption. Details in memory project-rust-op-deployment.
> - **Detection repair**: 5 log metrics/alerts had been broken by the migration, still on `service_name="api"`; fixed to `rust-op`, and the refresh_reuse alert was added.
> - **Least privilege**: frog-crud-api moved from the broad default SA → a dedicated SA (`frog-crud-api-runtime`, only datastore.user + the relevant secret). rust-idp uses `rust-op-runtime`. The RS private key is managed in Secret Manager.
> - **Not adopted**: mTLS / certificate-bound tokens (RFC 8705) were passed over because of the added infrastructure cost (sender binding is covered by DPoP).

---

## 0. Definition of the verification layers and how to read "✓"

| Layer | What it verifies/assures | Limits (what ✓ does not mean) |
|---|---|---|
| **L1 Tamarin** | The protocol **model** withstands a Dolev-Yao attacker under the stated premises | Does not show that the real Rust code matches the model |
| **L2 Crypto/libraries** | **Assumes correct** the signatures, hashes, base64 and constant-time comparison (p256/sha2/base64/subtle) | This layer is **not proved** in rust-idp (it is the scope of CryptoVerif/EasyCrypt) |
| **L3 Kani** | Machine-checks **a very small number of pure predicates** in the real code over all inputs (panic/overflow/logic) | Only the few bridged predicates out of about 11k lines. The rest is unverified |
| **L4 Operations** | Premises **assured by operations**, such as distributed atomicity, key secrecy and TLS | Outside the code. If operations break, the premises of the upper layers break |

"✓ L1" = "proved in the model, the code is a separate matter". "✓ L3" = "this predicate alone is proved in the code too". **Only when all layers line up is it end-to-end**, and at present they do not.

---

## 1. List of rust-idp's load-bearing premises (the core of this assessment)

Conditions that "break security if they break", and the **operational requirements derived** from them. Each premise is also a **premise under which** the corresponding Tamarin lemma holds (= what the model put as "under this condition").

| ID | Premise | Layer | If it breaks | Derived operational requirements / assurance |
|---|---|---|---|---|
| **A1** | **Atomicity of Firestore CAS** (single-use consumption of code/jti/CIBA/refresh is done with `cas_take` = delete conditioned on updateTime) | L4 | Double issuance/replay of authorization codes/tokens | Keep Firestore's region/SLA, apply the `cas_take` path to every consumption, and the `Store` contract test `code_reuse_revokes_issued_tokens` (run against both memory and Firestore). In L1, single use is proved with Tamarin `Once` / linear facts (model) |
| **A2** | **KMS signing keys stay out of process and are never exported** (ES256/RS256, Cloud KMS) | L4 | Forgery of every signature → impersonating the OP (a premise that Tamarin's `RevealOP` **does not happen**) | Minimize KMS permissions, rotate keys, fail closed (refuse to start if the key is missing). Fallback to Secret Manager / a temporary key at startup is subject to audit |
| **A3** | **Confidentiality of TLS termination** (Cloud Run / Firebase Hosting) | L4 | Stealing tokens in plaintext becomes easy (Tamarin abstracts this as "encryption to a key") | Enforce TLS, HSTS, certificate management. issuer=`https://id.amate.ai/oidc` (staging is `https://id-staging.amate.ai/oidc`) |
| **A4** | **Correctness of the crypto/encoding libraries** (p256, sha2, rsa, ed25519, base64, subtle `ct_eq`) | **L2** | Signature verification bypass, timing leaks and so on | Split three ways in [`docs/crypto-assumptions.md`](./crypto-assumptions.md): **(a) design security = established in the literature and citable (EUF-CMA of ECDSA/EdDSA/RSA, SHA-256 ROM/CR) / (b) implementation correctness = relies on crate audits and test vectors (deeper work with hax/Aeneas) / (c) constant time = relies on subtle**. Supply chain audited with cargo-deny (SHA pinning). Residual (b)(c) are in GAP |
| **A5** | **DPoP clock skew ≤60s / bounded jti TTL** | L4 + L3 | A wider replay window, unbounded growth of jti retention | Clock sync. The jti retention window is **proved bounded at ≤3600s by L3 `jti_ttl_is_bounded`** |
| **A6** | **Test surfaces excluded from production** (`FAPI{1,2}_X/Y/KID` / `FIDO_CONFORMANCE_ENABLED`) | L4 | Test clients/endpoints enabled in production | The test clients `fapi-1` and `fapi-2` are registered only when `FAPI{1,2}_X/Y/KID` are set. They were removed from production on 2026-11-25 and kept only on staging (production `/authorize?client_id=fapi-1` returns `invalid_client`). `/fido/*` returns 404 when `FIDO_CONFORMANCE_ENABLED` is not set |
| **A7** | **client_assertion exp ceiling (3600s) + jti single use** | L3 + L1 | Replay of long-lived assertions | **Window check + overflow safety proved by L3 `exp_in_window`**. jti single use depends on A1 |

> This list is the substance of the real goal: "make premises explicit and derive the operations needed". **Proofs come with premises**, and the premises (A1–A7) are supported by operations (L4) and assumptions (L2). Do not break this structure.

### 1.1 Token/credential lifetimes (measured 2026-06-09)

The framework asks for "token lifetimes **measured in minutes**". The values in the real code:

| Kind | TTL | Where | Assessment (ZT "minutes") |
|---|---|---|---|
| **access token** | **900s = 15 min** | `firestore_store.rs ACCESS_TTL` / `grants.rs expires_in:900` | ○ meets "minutes" |
| **id_token** | **900s = 15 min** (`exp = iat + 900`) | `grants.rs:78` | ○ |
| client_assertion exp ceiling | 3600s (+ jti single use) | `client_auth.rs MAX_ASSERTION_LIFETIME_SECS` (verified by L3 `exp_in_window`) | ○ acceptable as a one-time authentication material |
| DPoP proof jti | 300s = 5 min | `dpop.rs JTI_TTL` | ○ |
| PAR request_uri | 60s | `par.rs TTL_SECS` | ○ |
| CIBA auth_req | 300s = 5 min | `ciba.rs TTL_SECS` | ○ |
| refresh token | 14 days | `firestore_store.rs REFRESH_TTL` | Standard (for renewing short-lived access. Single-use rotation + **DPoP key binding** + theft detection depend on A1) |
| session cookie | 7 days | `firestore_store.rs SESSION_TTL` | Browser session. Not a token |

→ **All bearer/proof kinds are in minutes** and meet the framework's bar. Only refresh (14 days) and session (7 days) are long-lived, and neither is bearer access. Refresh is long-lived by design to renew short-lived access, and its security depends on A1 (CAS atomicity of single-use consumption).

#### Capacity hygiene of MemoryStore (resource exhaustion / DoS)

The TTLs in the table above are enforced on read by `doc_expired()` in the Firestore backend,
but the in-memory `MemoryStore` originally did not keep them, so expired entries could pile up without limit
(an attacker sending large numbers of /authorize, /par and /token requests could exhaust memory = DoS). It is now handled in two stages:

- **Lazy expiry**: each record is wrapped in `Expiring<T>`, which attaches an absolute expiry time; if it has expired on read,
  `None` is returned and the entry is removed at once (`store.rs`). This is also the reason introspection does not treat
  an expired AT as active.
- **Active sweep**: `Provider::spawn_store_sweeper` calls `Store::sweep_expired` (a no-op by default, implemented only in-memory)
  every 60 seconds, physically deleting entries that sit there without being looked up.
  Firestore expires on its own through its TTL policy, so it is a no-op there.

Retention periods are unified as **shared constants** in `store.rs` (`INTERACTION_TTL_SECS`=1 hour / `SESSION_TTL_SECS`=7 days /
`ACCESS_TTL_SECS`=900s / `REFRESH_TTL_SECS`=14 days), and FirestoreStore's `expiresAt` refers to
the same constants. Writing the numbers per backend leads to drift where only one side gets fixed and the other is forgotten,
so the substance of the TTL policy in the table above lives in this one place only. Only `code` reuses its own `expires_at` as its retention period
(the protocol expiry and the retention period are the same, so they are not managed twice).

Note that the "retention period" is a guard that protects the store's capacity, and is a separate concept from the token's own expiry (the `exp` of the signed JWT).
Even if the former is long, if the latter is short the token has expired as a bearer.

DoS through L7 bandwidth or connection rate is outside the scope of the application layer and is the responsibility of
a reverse proxy / Cloud Armor and the like (→ division of responsibility).

> **Found and fixed 2026-06-10 (DPoP sender binding missing from refresh)**: refresh tokens were not bound to the DPoP key (`RefreshToken` had no jkt). If a public client's (`token_endpoint_auth_method: none`) refresh token was stolen, an attacker could get sender-bound access tokens for the victim's account just by making a proof with their own key, so DPoP (RFC 9449) was completely bypassed on the refresh path. `mobile-rp`/`demo-rp` (both public + `dpop_bound`) were affected. **Fix**: added `RefreshToken.jkt` and bound it at issuance; `RefreshTokenGrant` checks the jkt of the presented proof before consumption (a mismatch gives `invalid_dpop_proof`, and the victim's RT is not consumed = also prevents DoS); rotation carries the binding over; unbound RTs are refused for public clients. Regression test: `grants::tests::regression_stolen_refresh_token_cannot_rebind_to_attacker_key` and others. This removes the asymmetry with the authorization_code path (which already checked the jkt at `grants.rs:180-189`).

---

## 2. Zero Trust Part III (6 control areas) × rust-idp × layer

The framework's tiers are **Foundation / Enterprise / Advanced**. rust-idp is an OAuth/OIDC **authorization server** = exactly the "**identity provider / short-lived credential infrastructure**" that the framework requires at Foundation (named in the original Part III Service authentication / Phase 5–6).

| ZT area | How rust-idp meets it | Layer tag | Verification artifact | Premises relied on | Assessment |
|---|---|---|---|---|---|
| **1. Identity & authentication** | Issues short-lived tokens as an OAuth IdP (hits F directly). Cryptographic client ID with private_key_jwt+JWKS (E equivalent). Sender-bound with DPoP. Human authentication meets the F bar with passkeys. Keys never exported with KMS | L1 + L3 + L2 | Tamarin #1/#4/#5, Kani `pkce_method_no_downgrade`/`redirect_uri_match_is_exact`/`exp_in_window` | A2, A4 | **Full F + E equivalent, backed by models/predicates** (not the whole code) |
| **2. Access control / least agency** | RAR mandate scoping, scope/aud restriction, DPoP cnf (only the key holder), exact redirect match, single-use codes, step_up | L1 + L3 | Tamarin #2/#3, Kani `redirect_uri_match_is_exact` | A1, A4 | **Backs credential-side scoping**. Runtime sandbox/network isolation is out of scope |
| **3. Observability & auditing** | `tracing` structured logs + **a request_id on every request, chained into domain logs (`event=token_issued` and so on)** (`web::request_trace`). Anomaly detection/immutable audit (E/A) not yet | L4 | `web::request_trace` (Request-ID chaining, Foundation tier) | — | **Foundation covered (Request-ID chaining). E/A not started** |
| **4. Behavioral monitoring & response** | Alertable events (`client_auth_failed`/`login_failed`/`kms_sign_failed`/http 5xx and so on) are emitted in structured form. Expected baselines and alert policies are defined in `docs/observability-alerts.md` (threshold values are not public; actual application is gated). Automated triage/statistical anomaly detection/SOAR not yet | L4 | [`docs/observability-alerts.md`](./observability-alerts.md) + existing events | — | **Foundation (signals + threshold definitions) covered. Actual application gated, E/A not yet** |
| **5. Input validation & output** | Some protocol input robustness (JAR/PAR, exp/nonce/jti, htu normalization). **output-control: sub is pseudonymized in logs** (`web::pseudonymize_sub`, no plaintext email left). Classifiers for LLMs are a different matter | L3 | Kani `strip_query_fragment_safe`/`exp_in_window`, `web::pseudonymize_sub` | A4 | **Input robustness + log PII pseudonymization ○, classifiers are a separate scope** |
| **6. Integrity & recovery** | Signature verification of every JWT/JWS (unforgeability proved *in the model*), KMS fail-closed, Cloud Run revision rollback, cargo-deny. The hand-written conversion `pad32` is **L3 verified** (no panic/underflow + correctness) | L1 + L3 + L4 | Tamarin unforgeability, Kani `pad32_safe`, past fixes | A2, A4 | **Partial match (`pad32` is L3 verified)** |

---

## 3. Mapping to Zero Trust Part IV (8 phases) (summary)

| Phase | Relation to rust-idp | Status |
|---|---|---|
| 1. Identify requirements | **This document (the premise list) is it** | Started (this document) |
| 2. Manage supply chain | cargo-deny SHA pinning CI. No AI-BOM/Scorecard/reachability | Partial |
| 3. Define agent boundaries | rust-idp is not an agent. It is **the side that issues** the scoped credentials that constrain agents | N/A (supply side) |
| 4. Defend prompt injection | LLM layer. Separate scope | Out of scope |
| 5. Secure tool access | "Short-lived tokens bound to the agent identity" = **supplies DPoP** | **Direct hit** (L1 #2) |
| 6. Protect agent credentials | Short-lived IdP issuance, per-client ID, nothing embedded, revocation (DCR register/revoke-client) | **Direct hit** (L1 #1, A2) |
| 7. Safeguard memory | Agent memory is separate. Replay prevention of rust-idp's own state = single-use CAS (A1) | Out of scope (* A1 is a similar mechanism) |
| 8. Measure what matters | Foundation for Request-ID correlation is in place (`web::request_trace`). Dwell time/anomaly detection not yet | Foundation started |

---

## 4. GAP (what is not verified)

**The most important section.** It states plainly **what is unverified** behind the ✓ marks. It follows the framework's own stance: "if unsure, the foundational controls still need work".

- **The broad code↔model gap**: L3 (Kani) has bridged only 5 predicates. The remaining roughly 11k lines are not verified by Kani. What L1 proves is the *model*, not the real code.
- **L2 crypto is assumed** (A4, split three ways in [`docs/crypto-assumptions.md`](./crypto-assumptions.md)). **(a) Design security is established in the literature and citable**, but **(b) the implementation correctness of the crates** (deeper work with hax/Aeneas) and **(c) constant time** (relies on subtle) remain. No machine proof is done within rust-idp.
- **Detection and response layer**: area 3 Observability has **Foundation (Request-ID chaining) implemented**. Area 4 Behavioral monitoring is **updated to Foundation achieved**: 6 log metrics (token_issued/client_auth_failed/login_failed/kms_sign_failed/dcr_registered/**refresh_reuse**) + **alert policies actually applied** (5xx, auth failure, signing key, KMS, DCR spike, **refresh token reuse**). **Remaining** (Enterprise/Advanced, Part V): immutable audit logs (append-only + integrity verification), statistical anomaly detection (baseline learning), automated response/agentic SOAR, automated first-pass triage.
- **Agent-specific areas** (prompt injection, tool access, memory poisoning) = outside rust-idp's scope. However, rust-idp's scoped, sender-bound, single-use credentials **contain the blast radius** even if these happen.
- **Least privilege / least agency**: separated into rust-idp=`rust-op-runtime` and frog-crud-api=`frog-crud-api-runtime` (only datastore.user + the relevant secret). **Remaining**: frog-crud-api's Firestore access (datastore.user) is not verified E2E (secret access has been confirmed).
- **Config integrity / signed deployments** (area 6 Enterprise) not started: Cloud Run Binary Authorization (only signed images can be deployed) is not in place. At present, `gcloud run deploy --source` is used with no signature verification.
- **AI-BOM / attestation / self-healing** (area 6 Advanced) not started.
- **Verification coverage of new code**: #41/B-4/B-5/B-6 have unit tests but are not covered by Tamarin/Kani. In particular, **the family-revocation chain-walk of B-4 + the CAS single use of mark_refresh_used** and **the SSRF guard of jwks_uri** would benefit greatly from property verification (Kani/property tests).
- **Rate limiting is friction, not a barrier** (the framework's Phase 5 says so plainly: "buy time but do not stop a determined agentic attacker"). DCR's rate limit is auxiliary and is not made load-bearing.
- ~~The "minutes" posture of the actual access token TTL is undocumented~~ → **measured and documented (§1.1)**: both access token and id_token are 900s = 15 min and meet the framework's "minutes". Only refresh (14 days) and session (7 days) are long-lived, and neither is bearer access.
- **Foundation's "automated first-pass triage"** is purely on the operations side and not built yet.

---

## 5. Rows that later Steps flip (linking this assessment to implementation)

Starting from this assessment, later Steps **turn specific gaps into covered**:

- **Step2 ✓ done** (Kani bridge for the Integrity conversion code, Kani `pad32_safe`) → flipped "hand-written conversion `pad32` unverified" in §2 area 6 to **L3 verified** (proved over all inputs: no usize underflow in `32 - b.len()` + matching slice length + left zero padding/tail preserved). We distinguished honestly: b64url is delegated to the base64 crate = **library (assumed in A4, not a verification target)**, and thumbprint is a fixed format + SHA256 = **correct by construction (lock)** (the only hand-written conversion is pad32).
- **Step3 ✓ done** (L4 runtime monitor Foundation, `web::request_trace`) → flipped the "Observability gap" in §2 area 3 and §3 phase 8 to **Request-ID chaining (Foundation tier) covered**. Every request gets a request_id; a span wraps the handler so existing domain logs (`event=token_issued` and so on) inherit the request_id; one line per response records method/path/status/latency; and the ID is also returned in a response header. **No secrets are logged, strictly**: only the path without the query, and headers/body/Authorization/DPoP proof/tokens are never recorded. **Threshold alerts (threshold/anomaly detection) and SOAR are out of scope (Enterprise/Advanced)**. If those are added later, hook the status/latency_ms of `event=http_request` and `token_issued` and so on as aggregation points (dwell time/coverage).
  - **Span inheritance is confirmed by a unit test** (`web::obs_tests`, which checks, with the same `fmt().json()` setup as production, that the span's request_id appears in domain logs). This is core behavior that type checking cannot show, so it has an explicit test. On deployment, smoke-check that the same request_id appears on both the `http_request` and `token_issued` lines for a real `/token`.
  - **Path parameters (uid/auth_req_id in `/login/{uid}` and `/ciba/{auth_req_id}/...`) are logged on purpose** = they are identifiers, not credentials (CIBA's auth_req_id is a handle). The query, which carries secrets, is excluded. This is a decision made for observability, not a mistake.
  - **Not handled (follow-up; not widened in this PR)**: Cloud Run/Firebase emit `X-Cloud-Trace-Context` (W3C `traceparent`), but this implementation only carries over `X-Request-Id` = in production a uuid is assigned almost every time, and IDs do not line up with platform-side logs. Internal correlation (rust-idp's own logs) works. If platform correlation is needed, add reading of the trace headers.

---

## References

- The conceptual ladder and the verification architecture: [`docs/security-ladder.md`](./security-ladder.md)
- L1 Tamarin models and the premise→mechanism mapping: [`formal/README.md`](../formal/README.md)
- L3 Kani harnesses: [`src/kani_harness.rs`](../src/kani_harness.rs)
