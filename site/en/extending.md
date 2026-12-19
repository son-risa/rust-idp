# Extending

This page is for developers who want to adapt rust-idp to their own environment. It says what you can replace, what you cannot replace yet, and how to change it safely.

## Terms

- **Extension point**: a place where you can plug in your own implementation. Most are traits. You plug them in with the `with_*` functions of `Provider`.
- **Contract tests**: a set of tests for the rules of a trait. The same tests run against every implementation. They live in `src/*_contract.rs`. One macro call runs all of them against an implementation.
- **No extension point yet**: the current code has no place to plug in. To add one, first decide its shape: the trait's functions and its rules.

## Integration types

rust-idp serves one organization (single tenant). One rust-idp is one issuer. A relying party that works with several organizations connects to a separate rust-idp for each organization.

There are three ways to use rust-idp. Each one is meant to have its own extension points. Only type A works today. Types B and C are planned and not written yet.

| Type | What rust-idp holds | Status |
|---|---|---|
| A. Start right away on Cloud Run and Firestore, at almost no cost within their free tiers. Billing must be enabled, and a few charges have no free tier ([costs](get-started.md#costs)) | The users and their sign-in credentials, such as passkeys | Available today. A small organization that one machine can serve can use SQLite instead (Example 1) |
| B. Run next to your own system and use its existing sign-in | Only the tokens. Your system shows the sign-in page and checks who the user is | Planned. Not available yet |
| C. Keep the data in an RDB (PostgreSQL) and read an existing user table | Only the sign-in credentials. The users are read from the existing table | Planned. Not available yet. PostgreSQL waits until someone needs it |

Type B takes the shape of Ory Hydra. The endpoints stay in rust-idp. rust-idp hands the sign-in to your system with a challenge and receives the result. rust-idp will not take the other shape, used by Authlete, where the endpoints live on your side.

### Extension points for the types

| Extension point | Used by | Status |
|---|---|---|
| Storage: `DocumentStore`. Get by key (`get_doc`), compare-and-swap (`create_if_absent`, `set_doc_if_unchanged`, `delete_doc_if_unchanged`), filter by one field value (`query_eq`), list newest first (`list_recent_ordered`), delete expired entries (`sweep_expired`) | All types | Available today. Implementations: memory, Firestore, SQLite |
| Delegating the sign-in | Type B | Planned. Not available yet |
| Looking up users | Type C | Planned. Not available yet. Today the users are the `accounts` collection in `DocumentStore` |
| Environment: signing keys, mail, secrets | All types | Partly available. Signing keys: Cloud KMS, with Secret Manager as a fallback, is available; key files are planned. Mail: Resend is available; SMTP is planned. Secrets are read from Secret Manager and environment variables; there is no extension point for them yet |

The planned extension points are built in this order: delegating the sign-in, then looking up users, then PostgreSQL.

The rules each planned extension point is to keep are drafted below. They become promises in the ledger, with contract tests, when the extension point is built.

| Extension point | Draft rule |
|---|---|
| Delegating the sign-in | D1. A sign-in ticket can be used once, and it expires |
| | D2. A ticket is bound to the request it was issued for (client, redirect_uri, PKCE) and cannot be used for another request |
| | D3. The API that returns the result accepts only an authenticated caller |
| | D4. No authorization code is issued for a sign-in whose result was not received |
| | D5. A `sub` that is received is accepted only if it is not empty and fits a fixed length and character range |
| Looking up users | U1. The same person always gets the same `sub`, which is not empty and fits a fixed length and character range |
| | U2. No token is issued to a person who is deactivated or deleted (extends today's rule for accounts to the extension point) |
| | U3. Only the claims that the token's scope allows are returned (extends today's rule for claims to the extension point) |

### Scale

On Cloud Run, rust-idp runs with at least 0 instances (none stays running) and at most 3. One instance is meant to handle 30 people signing in at the same time. With Firestore, the rate limit counts and the single-use records (such as authorization codes and jti) are kept in the shared storage. So each limit and each single-use record is one for all instances, and they still hold when instances are added.

## Extension axes

| Axis | Examples | Extension point | Contract tests |
|---|---|---|---|
| Where it runs | Cloud Run, VPS, k8s | Where the parts are assembled. The binary is assembled in `src/main.rs` and `src/gcp.rs`. As a library, you build the `Provider` in your own `main` | None |
| Storage | In memory, Firestore, SQLite → PostgreSQL | `DocumentStore` (`with_document_store`), `Store` (`with_store`), `CibaStore` (`with_ciba`), `FidoStore` (chosen inside `FidoState::from_env`; there is no `with_*`) | Yes: `document_store_contract.rs`, `store_contract.rs`, `ciba_store_contract.rs`, `fido_store_contract.rs` |
| Keys and signing | Cloud KMS → key file, Vault, other KMS, HSM | `JwsSigner` (`with_signer`, `add_signer`). `sign` returns an error when it cannot sign; rust-idp then refuses with `server_error` and issues no token | Yes: `jws_signer_contract.rs` |
| How users are verified | Passkeys → an existing password DB, LDAP/AD, an upstream IdP | No extension point yet. Passkey verification is written directly in `src/webauthn.rs` and the registration flow | None |
| Where users come from | Own sign-up → an existing user DB, SCIM | No extension point yet. The user list is the `accounts` collection in `DocumentStore`. Sign-up, deactivation and token issuance read it directly. Claims for the id_token and similar come from `Store::find_account` | None. `find_account` is not in the `Store` contract tests |
| How messages are sent | Resend → SMTP, SES | `Mailer` (`with_mailer`) | Yes: `mailer_contract.rs` |
| What it connects to | OIDC RPs, API introspection → forward-auth in front of an existing site that uses Basic auth, SAML | No extension point yet. `rust_idp::router` builds the routes | None |
| Authorization types | Grant types, request checks | `GrantHandler` (`with_grant`), `AuthorizationCheck` (`with_check`), `ResponseMode` (`with_response_mode`) | Yes: `grant_handler_contract.rs`, `authorization_check_contract.rs`, `response_mode_contract.rs` |
| Client authentication | private_key_jwt, Basic → mTLS | `ClientAuthMethod` (`with_client_auth`), `DpopVerifier` (`with_dpop`). For mTLS, the input `ClientAuthInput` has no field for the client certificate. Start by extending the input | Yes: `client_auth_contract.rs`, `dpop_verifier_contract.rs` |
| Observability | OpenTelemetry and others | No extension point yet. rust-idp writes its logs with `tracing`. As a library, your application chooses the `tracing` subscriber. The binary sets its subscriber in `src/main.rs` | None |
| Multi-tenancy | Several issuers in one process | Not supported, by design. rust-idp serves one organization, and one `Provider` has exactly one issuer. For several organizations, run one rust-idp per organization | None |

The contract test modules are `#[cfg(test)]`, and their macros are visible only inside the crate. So an implementation that should run the contract tests goes inside this crate. For example, the SQLite implementation (`src/sqlite.rs`) calls the macros from its test module.

## What works today without the gcp feature

A binary built without the `gcp` feature is assembled like this (`src/main.rs`):

- Storage: `MemoryDocumentStore`, and a `MemoryStore` that reads it. CIBA uses `MemoryCibaStore`. All of them are lost when the process stops. If you build with the `sqlite` feature and set `SQLITE_PATH`, storage goes into an SQLite file instead (Example 1).
- Signing key: a new ES256 key on every start. There is no RS256 key.
- Mail: `LogMailer`. It sends nothing and writes the link to the log.
- Passkey sign-up and sign-in: they work, in memory.
- What does not work: the admin subcommands (they use Firestore), and CIBA push notifications (FCM).
- Listening: only on `127.0.0.1` and `[::1]`. To accept outside traffic, put a reverse proxy in front.
- If `K_SERVICE` is set (on Cloud Run), it refuses to start.

As a library, `Provider::new` alone has no `DocumentStore`. Then passkey sign-up and sign-in, PAR, dynamic client registration and the admin pages answer with 503 or a similar error. Calling `with_document_store` makes them work.

The in-memory setup is only for trying rust-idp out. A restart deletes the registered users and their passkeys.

## Example 1: Run on a VPS without a database server

Use one SQLite file as storage. Build without the `gcp` feature.

The SQLite implementation exists. Build with the `sqlite` feature and set the environment variable `SQLITE_PATH` to the path of the file.

```sh
cargo build --release --features sqlite
SQLITE_PATH=/var/lib/rust-idp/idp.sqlite ./target/release/rust-idp
```

- With `SQLITE_PATH`, one file holds users, passkeys, sign-up tokens, PAR, DCR and more (`DocumentStore`), sessions, authorization codes and tokens (`Store`), and CIBA requests (`CibaStore`). If the file does not exist, it is created so that only its owner can read and write it (0600). If it cannot be opened, the binary does not start.
- Without `SQLITE_PATH`, storage stays in memory as before. A binary built without the `sqlite` feature refuses to start when `SQLITE_PATH` is set. Otherwise it would run in memory and lose the users when it stops.
- Only one process opens the file. It is opened with WAL and `synchronous=FULL`. Do not share one file between several processes.
- Make the file and its directory readable only by the user that runs rust-idp (600 for the file, 700 for the directory). Token and session ids are used as document ids.
- Take copies with `sqlite3` `.backup` or `VACUUM INTO`. If you `cp` only the file while rust-idp runs, the copy misses the commits that are still in `-wal`.
- So you cannot add more instances. This suits a small organization that one machine can serve, and if that machine stops, sign-in stops too. To run several instances, use storage that several instances can share, such as Firestore.
- The implementation is `src/sqlite.rs`. Only `DocumentStore` is written for SQLite. `Store` and `CibaStore` reuse the implementations built on `DocumentStore` that Firestore also uses. `document_store_contract_tests!`, `store_contract_tests!` and `ciba_store_contract_tests!` run against a file in a temporary directory.
- `FidoStore` (storage for the FIDO2 conformance endpoints, `/fido/*`) has no SQLite implementation. Those endpoints are mounted only when `FIDO_CONFORMANCE_ENABLED` is set, and they keep their data in memory. Production passkey sign-in uses `DocumentStore`.
- The `rusqlite` crate bundles the SQLite library (C) and builds it. The build machine needs a C compiler.

Not there yet:

- **Reading the signing keys from files.** A binary built without `gcp` creates a new ES256 key on every start. A restart changes the key, and the JWKS changes with it. `Es256Signer::from_scalar_b64` and `Rs256Signer::from_pkcs8_pem` exist, and both types already run `jws_signer_contract_tests!`. Add the code that reads the file and plugs the signer in with `with_signer` and `add_signer`.
- **A `Mailer` that sends over SMTP.** A binary built without `gcp` uses `LogMailer`. It sends nothing and writes the link to the log. Implement `Mailer` with SMTP and call `mailer_contract_tests!`. Pass it an `Outbox` that reads what arrived from the recipient's side. If delivery can fail, also pass an `Outbox` whose recipient refuses.

Good to know:

- rust-idp forbids only `unsafe` inside its own crate (`#![forbid(unsafe_code)]`). It does not forbid dependencies that contain C. With the `sqlite` feature, the C code of SQLite goes into the binary.
- The record that lets each JAR, DPoP and `private_key_jwt` jti through only once (`NonceStore`) is not a trait. It is either in memory or in Firestore. On one machine, memory is enough. A restart clears it, though.

## Example 2: Run with PostgreSQL

Like `src/sqlite.rs`, write only `DocumentStore` for PostgreSQL. `Store` and `CibaStore` can then reuse the implementations built on `DocumentStore` (`FirestoreStore` and `FirestoreCibaStore`). Those two are inside `#[cfg(any(feature = "gcp", feature = "sqlite"))]`, so add your PostgreSQL feature to that cfg. For the tests, call `document_store_contract_tests!`, `store_contract_tests!` and `ciba_store_contract_tests!` (and `fido_store_contract_tests!` if you expose `/fido/*`), and make them pass.

With PostgreSQL, check these points.

- Single-use operations (`take_doc`, `take_code`, `mark_refresh_used` and others) let only one caller through, even under concurrent calls. The contract tests include concurrent tests (`racing_*`). Use row locks, or a conditional `UPDATE ... RETURNING`.
- `*_if_unchanged` writes only when the version matches the one that was read. Keep a version column.
- With several processes, anything in memory is separate per process. The rate limit counts live in `DocumentStore` (the `rateLimits` collection), so all processes that share the store share one limit. The jti record (`NonceStore`) is in memory except in the Firestore wiring. To keep the jti record in PostgreSQL, start by turning `NonceStore` into a trait. The cache of private_key_jwt public keys (5 minutes) is also per process, so a client key change can take up to 5 minutes to reach every process.

## Example 3: Connect a site that has its own user DB and uses Basic auth

This example spans three axes. None of them has an extension point yet. For each one, this section gives a possible shape and examples of rules to decide first.

### Verify with existing passwords, then move users to passkeys (how users are verified)

A possible shape:

```rust
#[async_trait]
pub trait PasswordVerifier: Send + Sync {
    /// Returns the account_id on a match, None otherwise.
    async fn verify(&self, login: &str, password: &str) -> Result<Option<String>, String>;
}
```

Add a password field to the sign-in page. After a successful check, lead the user to register a passkey.

Examples of rules to decide first:

- Compare passwords in constant time (`subtle` is already a dependency).
- Limit the number of failures. Count per user and per source IP.
- Never write a password to the logs. Do not put it in error messages either.
- Return the same response for an unknown user and for a wrong password.
- Once a user has registered a passkey, stop accepting their password.

### Read the user list from the existing DB (where users come from)

A possible shape:

```rust
#[async_trait]
pub trait AccountDirectory: Send + Sync {
    async fn find(&self, account_id: &str) -> Result<Option<Account>, String>;
    async fn is_active(&self, account_id: &str) -> Result<bool, String>;
}
```

Today, sign-up, deactivation and token issuance read the `accounts` collection directly. Change those reads to go through the extension point.

Examples of rules to decide first:

- Do not issue new tokens to a user who is disabled in the existing DB.
- Keep the mapping from the existing DB's id to the id_token `sub` stable.
- If the existing DB does not answer, refuse and issue no token.

### Put the site behind rust-idp (what it connects to)

There are two shapes.

- **forward-auth**: on every request, the reverse proxy asks rust-idp whether the session in the cookie is valid. If it is, the proxy passes the user's id to the site in a header. The site stops using Basic auth and reads that header. On the rust-idp side, add a route that checks the session and returns the header.
- **OIDC RP**: add an OIDC RP library to the site and let rust-idp handle sign-in. rust-idp needs no change. The site needs larger changes.

Examples of rules to decide first for forward-auth:

- The proxy overwrites the user id header on every request. It drops any header with the same name that comes from outside.
- Only requests that went through the proxy reach the site.
- If the session check fails, the request does not go through.

## How to extend safely

This flow assumes an AI writes the implementation.

1. **Write the rule as a sentence.** A person decides it. Write it so that anyone can tell whether it was kept, for example "never write a password to the logs".
2. **Turn it into tests.** Write at least one test per rule. At this point the tests fail.
3. **Implement.** You are done when two things hold: the new tests pass, and every existing test still passes.
4. **Change the code on purpose and check that the tests fail.** Delete a line that keeps the rule, or invert a condition. If the tests still pass, they have a gap. Fix the tests and try again.
5. **For an extension point with contract tests, call the macro in one line.** The rules that the earlier implementations had to keep then apply to the new one in the same way.

## Related pages

- [Get started](get-started.md)
- [Verification](verification.md)
- [Design documents](design-docs.md)
