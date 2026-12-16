# formal/ — verifying the rust-idp protocols with Tamarin

This is the working part of the "verification architecture" in [`docs/security-ladder.md`](../docs/security-ladder.md).
It verifies the **protocol logic layer** symbolically (against a Dolev-Yao attacker) and **brings out the premises** each property rests on.
The output of this layer is the mapping from each premise (abstract) to what rust-idp does to guarantee it (concrete).

## Running

```sh
brew install tamarin-prover          # also installs maxima/graphviz etc.
tamarin-prover --prove formal/oauth_code_pkce.spthy
# to browse in the interactive GUI:
tamarin-prover interactive formal/oauth_code_pkce.spthy   # → http://127.0.0.1:3001
```

A first version may need `sources`/`reuse` lemmas (if open chains or non-termination show up, add them and iterate).
**"Tamarin gets stuck = a missing premise becomes visible" is itself a gain**; the proof does not have to be perfect from the start.

## Running in CI (`.github/workflows/formal.yml`)

On PRs that touch `src/**`, `formal/**`, `Cargo.toml` or `Cargo.lock`, and on pushes to main, the following two run.

- **Tamarin**: `formal/check.sh` runs every `formal/*.spthy` with `--prove --auto-sources` and checks the result of each lemma against
  [`expected.tsv`](./expected.tsv). For the main models every lemma is expected to be verified; for the NEG versions, the lemmas named in
  each section below are expected to be falsified. The job is red if a result differs, a model or lemma is missing from the table, one in
  the table did not run, or wellformedness does not pass. When you add a model or change a lemma, fix `expected.tsv` in the same PR (also
  put the `AUTO_typing` that `--auto-sources` adds into the table).
- **Kani**: `formal/check-kani.sh` runs every harness with `cargo kani` and checks the names of the harnesses that came out SUCCESSFUL
  against [`kani-harnesses.txt`](./kani-harnesses.txt) (Kani 0.68.0). The job is red if a harness disappeared, was added, was renamed or
  failed. When you add or remove a harness, fix the list in the same PR.

```sh
formal/check.sh      # check against the Tamarin expectations table locally
formal/check-kani.sh # check all Kani harnesses against the list locally
```

The "premises brought out → what rust-idp does to guarantee them" tables in the sections below are generated from [`premises.json`](./premises.json) (the list of premises, each with its guarding code, tests and Kani harnesses,
or the reason it cannot be tested). This file uses the `en` text of each premise; [`README_ja.md`](./README_ja.md) uses the Japanese `premise` and `assurance`. Do not write the part between `<!-- premises: {model} -->` and `<!-- /premises -->` by hand;
regenerate it with `UPDATE_PREMISE_TABLES=1 cargo test formal_ledger` (this rewrites the regions of both READMEs). Put premise tables only inside these regions and do not write premise tables outside them (lines outside the regions are not checked). `formal_ledger_tests` in `cargo test` checks that each region in both READMEs is byte-identical to the table generated from
the list of premises, the form of the IDs in the list and overlaps of (id, model), that the models and functions the list points to exist, and that the Kani harnesses
are in `kani-harnesses.txt`. In the CI test job, `formal/check-ledger-tests.sh` checks the test names in the list of premises for an exact match against
the output of `cargo test -- --list`, and also rejects tests marked `#[ignore]`.

## Model #1: authorization code + PKCE + client authentication → token

The target is a confidential client (equivalent to private_key_jwt = DCR/FAPI clients). Flow:

1. The client generates `~v` (code_verifier) and sends `h(~v)` (code_challenge) over the **front channel** (visible to the attacker)
2. The AS issues the authorization code `~code` and redirects (the attacker **can intercept** the code)
3. The client makes a **token request** with code + `~v` + a signature (client_assertion)
4. The AS checks **single use of the code + client authentication + PKCE (`h(v)=challenge`)**, and delivers the token **encrypted to the client key (TLS abstraction)**

### Properties verified (lemmas)
| lemma | Claim | Meaning |
|---|---|---|
| `executable` | An honest run can complete | Sanity check that the model is not dead |
| `code_single_use` | Two tokens never come from the same code | Single use of the authorization code |
| `token_secrecy` | The attacker cannot learn the honest client's token (unless keys leak) | Resistance to an attacker who controls the network |

## Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-06-09)

- `tamarin-prover --prove --auto-sources formal/oauth_code_pkce.spthy`
  → **all 3 lemmas verified** (about 0.6s, all wellformedness checks pass, no extra sources lemmas needed).
  = Under the premise set {P-SINGLEUSE, P-VERIFIER, P-CKEY, P-REG, P-TLS}, the properties hold **sufficiently** against an attacker who controls the network.
  The proof of `token_secrecy` shows that "the only way for the attacker to learn the token is a Reveal of the client key" = it backs up **the necessity of P-CKEY**.
- **Necessity experiment**: `oauth_code_NEG_no_singleuse.spthy` (a variant that makes `AS_Code` persistent, removing single use)
  → `code_single_use` is **falsified (attack trace found)**; `token_secrecy` stays verified.
  = **Atomic single use (P-SINGLEUSE) is "necessary"**. Without it, two tokens come from one code (replay of the token request).
    The role of single use is **specific to stopping code reuse** (it does not affect token_secrecy).
  = A **machine-checked necessary and sufficient** condition for stage 0, "a claim ticket is good only once".
- **Public client variant** `oauth_code_pkce_public.spthy` (like demo-rp = `none` + PKCE, no client authentication)
  → all 3 lemmas verified. **PKCE works as the only defense**.
- **Necessity experiment (PKCE)** `oauth_code_public_NEG_no_pkce.spthy` (removes the PKCE check from the public client)
  → `token_secrecy` is **falsified (code interception attack trace found)**.
  = For a public client, **PKCE is "individually necessary"**. Without it, the attacker exchanges the intercepted code as-is and gets the token.
- **Summary (the derivation of premises for #1 is complete, machine-checked down to the nuances)**:
  - **Confidential client** (private_key_jwt = DCR/FAPI): client authentication and PKCE are **redundant defense in depth** (each one alone stops the attack).
  - **Public client** (none = demo-rp, public DCR clients): **PKCE alone is necessary** (without it, code interception succeeds).
  - **Single use** (P-SINGLEUSE) is necessary in both.

## Premises brought out → what rust-idp does to guarantee them (the output of this layer)

<!-- premises: oauth_code_pkce.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-SINGLEUSE | The authorization code is **consumed once, atomically** (`AS_Code` is linear) | Code consumption in the store (single use). The `Store` contract test `code_reuse_revokes_issued_tokens` (run against both memory and Firestore) |
| P-CODEFRESH | The authorization code is **unguessable** (CSPRNG = Fr) | Code generation (random) |
| P-VERIFIER | The PKCE verifier is **secret**, and the AS checks `h(verifier)=challenge` | `CheckPkce` (accepts S256 only, `auth_checks.rs`) |
| P-CKEY | The client private key is **kept secret** (if it leaks, token_secrecy breaks) | private_key_jwt (`client_auth.rs`). rust-idp **holds only the public key** |
| P-REG | The client is **registered in advance** and the AS knows its public key | `with_client` / DCR (`clients` registration, `resolve_client`) |
| P-TLS | The token delivery channel is **confidential** and reaches the right client (abstracted in the model as encryption to a key) | TLS (Firebase Hosting / Cloud Run) + token endpoint |
<!-- /premises -->

- (Attacker model) Withstands a network attacker with full control of In/Out (guarantee: —)

→ "**`token_secrecy` holds against attacker X (controls the network), under the premises {P-SINGLEUSE, P-VERIFIER, P-CKEY, P-REG, P-TLS}**".
This is the one line for the goal "make the premises explicit".

## "Design insights" this model shows

- **For a confidential client, both client authentication and PKCE stop the attack, and either one alone can block the exchange (defense in depth).**
  PKCE becomes **the main actor (necessary) for a public client (no client authentication)**. → Modeling the public client as a separate variant in the next version makes "the necessity of PKCE" visible.
- **The necessity of single use** shows up in `code_single_use`, not in `token_secrecy`. Making `AS_Code` persistent breaks `code_single_use` (worth trying locally).
- Exact redirect_uri matching is not modeled in this version (code interception is assumed, and the exchange is blocked by client auth + PKCE). Making redirect explicit in the next version brings in control over **where** the code is delivered.

## Known limits / next version (roadmap)

- User authentication/consent is abstracted (**WebAuthn is roadmap #4**).
- The public client (no client auth, PKCE as the main actor) is a separate variant (next version).
- TLS is abstracted as "encryption to the client key" (real TLS is server authentication). The next version makes the TLS session explicit.
- The lemmas in a first version may need `sources`/`reuse` lemmas.

Roadmap (the "Tamarin modeling roadmap" in [`docs/security-ladder.md`](../docs/security-ladder.md)):
**#1 authorization code + PKCE (this file) → #2 DPoP sender constraining → #3 CIBA + RAR mandate → #4 WebAuthn → #5 ID token → #6 composition**.
Each model produces one set of "attacks it prevents + premises it needs", and the more we stack, the more of rust-idp's premise set gets filled in.

---

## Model #2: DPoP sender constraining (RFC 9449)

`dpop_binding.spthy` — focuses on the token **use phase** (verification at the resource server, RS). Issuance is abstracted from #1.
It verifies that **"a stolen bearer access token cannot be used without the DPoP private key"**.

Flow: the AS issues the token bound to `cnf.jkt = h(DPoP public key)` → the client presents the token + a DPoP proof
(signed with the DPoP key, containing htm/htu/jti/ath) to the RS → the RS checks the cnf.jkt match, the proof signature and single-use jti, and allows access.
The attacker can steal the token (`Steal_Token`).

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
- `dpop_binding.spthy` → `executable` / `dpop_sender_constraining` **verified** (about 0.8s).
- Necessity experiment `dpop_NEG_no_cnf.spthy` (removes the cnf.jkt check) → `dpop_sender_constraining` **falsified (attack trace found)**.
  = **The cnf.jkt binding check is necessary**. Without it, the attacker can attach **a proof made with their own key** to a stolen token and get past the RS.

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: dpop_binding.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-DKEY | The DPoP private key is kept secret (if it leaks, the binding is void) | Held on the client side. rust-idp only verifies the proof and **holds no key** |
| P-CNF | The RS checks "key thumbprint of the proof = cnf.jkt of the token" | `authenticate_token` (`at.jkt` matches the proof's jkt). Introspection exposes cnf.jkt |
| P-PROOFSIG | Signature verification of the DPoP proof (ES256) | `Es256Dpop` (`dpop.rs`) |
| P-JTI | Single-use jti of the DPoP proof (replay prevention) | Single-use jti store (`NonceStore` / distributed on Firestore) |
<!-- /premises -->

→ Derived operational requirement: **the RS must check that the token's cnf.jkt matches the key thumbprint of the DPoP proof** (without it, stolen tokens get through).

### Limits / next version
- Token issuance is abstracted from #1 (**#6 composition** joins #1 × #2).
- htm/htu are carried in the payload (exact matching is a partial model). Single-use jti is included, but a separate lemma for "proof non-replay" is left for later.

---

## Model #3: CIBA (decoupled approval) + RAR mandate

`ciba_rar.spthy` — specific to rust-idp and thinly covered in academic work too. The central threat is **"the user is made to approve a request different from what they saw"**.
Parties: the client (consumption device = ciba-rp) / the AS / the user (authentication device, passkey).
The attacker **can manipulate the notification channel to the user** (the threat of a swapped display).

Properties verified: **binding integrity** (a token issued for (arid,m) ⇒ the user approved "exactly that" (arid,m)) and
**single-use mandate** (two tokens never come from the same auth_req_id).

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
| Model | Result |
|---|---|
| `ciba_rar.spthy` | `executable` / `binding_integrity` / `mandate_single_use` **verified** |
| `ciba_NEG_no_binding.spthy` (removes the binding of the approval to the mandate) | `binding_integrity` **falsified (swapped-display attack trace)** |
| `ciba_NEG_no_singleuse.spthy` (makes Pending persistent) | `mandate_single_use` **falsified (replay)** |

→ **The binding check is necessary** (without it, the mandate the user approved and the mandate issued differ = the central CIBA threat).
→ **Single use of the mandate is necessary** (without it, multiple tokens come from the same auth_req_id).

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: ciba_rar.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-BIND | The user's approval **commits to a concrete mandate**, and the AS issues only the approved mandate | binding_message + authorization_details tied to auth_req_id for display and approval; the approved mandate goes into the token |
| P-UREAD | **The user reads the binding_message** (a human premise outside the model) | The UI shows the binding_message (assuming "commit to what you saw"). amate does not show authorization_details (the mandate) yet. The Web /ciba does not show it either, so there is no approval screen that shows the mandate today (planned in amate-apple) |
| P-MSINGLE | The mandate (auth_req_id) is **consumed once** | `mandate_consumed` CAS (/oauth/mandate/consume) + single use in the CIBA store |
| P-CAUTH | **Client authentication** on backchannel and poll | ciba-rp Basic (confirmed on a real device with live e2e) |
| P-UAUTH | Approval is **user authentication** (passkey) | Passkey approval in the approval app (amate) and the Web /ciba |
<!-- /premises -->

- (Anti-spam) **Rate limiting** of unauthenticated triggers (guarantee: `ciba_rate` (**outside symbolic verification** = a quantitative property))

→ Derived operational requirements: **cryptographically bind the user's approval to the concrete mandate, and have the AS issue only the approved mandate** (without it, the display can be swapped). **Consume the mandate only once**.

### Limits
- "The user reads it" is a human premise that cannot be captured symbolically (P-UREAD). The model expresses only up to "the user commits to the m they saw".
- Anti-spam (quantitative) is outside Tamarin's scope (rust-idp handles it with `ciba_rate`).

---

## Model #4: WebAuthn / FIDO2 user authentication (passkey)

`webauthn.spthy` — what "authentication" in stages 1–3 really is: the place inside OAuth/CIBA where the AS authenticates the user.
The attacker **can lead the user to any origin** (this represents phishing).

Properties verified: **authentication** (unforgeability) + **origin binding** (anti-phishing, the core of passkeys) + **single-use challenge** (anti-replay).

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
| Model | Result |
|---|---|
| `webauthn.spthy` | `executable` / `authentication` / `challenge_single_use` **verified** |
| `webauthn_NEG_no_origin.spthy` (removes the origin check) | `authentication` **falsified (phishing attack trace)** |
| `webauthn_NEG_no_singleuse.spthy` (makes Pending persistent) | `challenge_single_use` **falsified (replay)** |

→ **Origin binding is necessary** (without it, the real RP accepts an assertion from a fake origin = phishing).
→ **Single use of the challenge is necessary** (without it, assertions can be resent).

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: webauthn.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-AKEY | The authenticator credential key is kept secret | Secure enclave. rust-idp **holds only the public key** |
| P-ORIGIN | The RP checks origin/rpId == itself | `webauthn::verify_authentication` (origin + rpIdHash) |
| P-CHAL | The challenge is fresh + single use | `create/consume_webauthn_challenge` (single use. With the updateTime CAS delete `Firestore::take_doc`, only one of two concurrent requests gets through) |
| P-SIG | Signature verification with the registered public key | `webauthn::verify_authentication` |
<!-- /premises -->

- (Anti-clone) signCount increases monotonically (guarantee: the signcount check (**outside the symbolic model** = anomaly detection))

→ Derived operational requirements: **the RP must check that origin/rpId are its own** (without it, phishing) / **the challenge is single use**.

### Limits
- signCount (anti-clone) is "clone anomaly detection", not "forgery prevention", and is outside the scope of the symbolic model.
- The browser's SOP (enforcing rpId=origin) is abstracted as "the authenticator signs the o of the context".

---

## Model #5: OIDC ID token (the atom of federation)

`id_token.spthy` — the OP asserts the user's identity to the RP (signed). Multiple RPs (so aud binding matters).
The attacker, **as a malicious RP, can forward the victim RP's nonce into its own OP login** (audience confusion / cut-and-paste).

Properties verified: **unforgeability** + **aud binding** (a token for RP1 cannot be used at RP2) + **nonce freshness** (prevents resending old tokens), combined into `idtoken_integrity`.

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
| Model | Result |
|---|---|
| `id_token.spthy` | `executable` / `idtoken_integrity` **verified** |
| `id_token_NEG_no_aud.spthy` (removes the aud check) | `idtoken_integrity` **falsified (audience confusion)** |
| `id_token_NEG_no_nonce.spthy` (removes the nonce check) | `idtoken_integrity` **falsified (replay)** |

→ **aud binding is necessary** (without it, RP2 accepts a token meant for RP1) / **nonce freshness is necessary** (without it, old tokens can be resent).

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: id_token.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-OPKEY | The OP signing key is kept secret | ES256 / Cloud KMS (the key is never loaded into the process) |
| P-AUD | The RP checks aud == its own client_id | OP side: aud=client_id in the token. RP side: each RP's responsibility. The built-in demo-rp receives the token directly from the token endpoint and does not look at aud |
| P-NONCE | The nonce is fresh + the RP checks it matches | OP: puts the nonce of the authorization request into the token. RP: verifies the nonce |
| P-SIG | The RP verifies the signature with the OP's JWKS | discovery / JWKS published; the RP verifies |
| P-ISS | Checking iss (the issuer) (prevents IdP mix-up) | iss=OP in the token. The RP verifies with the OP's key (the model expresses this as binding to the OP key) |
<!-- /premises -->

→ Derived operational requirement: **the RP must check aud == itself, nonce == its own flow, iss == the expected OP, and the signature** (without these: audience confusion / replay / mix-up).

### Limits
- User authentication/consent is abstracted in #4 (joined in **#6 composition**).
- iss/mix-up is partly expressed through binding to the OP key (an explicit mix-up experiment is left for later).

---

## Model #6: composition (#1 authorization code + PKCE + client authentication × #2 DPoP × #4 user consent)

`composition_code_dpop.spthy` — rust-idp's FAPI2 login (confidential client = DCR/FAPI).
**End-to-end resource secrecy**: a legitimate user's protected resource does not leak to the attacker as long as neither the DPoP key nor the user key leaks.

### ★ The composition was not straightforward (formal verification brought hidden premises to light)
The first composition was **falsified twice**, and Tamarin forced us to make explicit the premises that the abstraction had dropped:
1. **Binding of user consent is necessary**: a code should come out only when "the user consented to *that particular client*".
   Without it, anyone's client could get the user's authorization (first falsify). → Added `U_Consent`.
2. **A public client can be taken over by spoofing client_id** (which **exact redirect_uri matching** is supposed to prevent).
   The model had abstracted redirect_uri away (second falsify). → Switched to a confidential client (client authentication).
3. Then `executable` was falsified (no trace) → found and fixed **a bug in the model**: a mismatch in the token-use message format.

This is a living example of "individually safe does not mean the composition is safe" and "you cannot hide premises until the proof is complete".

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
| Model | Result |
|---|---|
| `composition_code_dpop.spthy` | `executable` / `comp_resource_secrecy` **verified** (not vacuous = the honest flow goes through) |
| `composition_NEG_no_cnf.spthy` (removes cnf, #2) | `comp_resource_secrecy` **falsified (a stolen token gets past the RS)** |
| `composition_NEG_no_clientauth.spthy` (removes client authentication, #1) | `comp_resource_secrecy` **falsified (the attacker redeems a stolen code)** |

→ **#2 (cnf) and #1 (client authentication) are each individually necessary** (removing either breaks end-to-end security).
→ PKCE and consent are **redundant as defense in depth** for a confidential client (client auth protects redemption).
   Their individual necessity shows up **in the context of a public client** (the two falsifies above are exactly that).

### Conclusion of the composition
**End-to-end security appears only when #1 (protecting redemption) and #2 (making stolen tokens useless) overlap**:
- #1 only: the token reaches the legitimate client, but if stolen it can be used (without #2).
- #2 only: stolen tokens are useless, but the attacker can redeem from the start (without #1).
- Both + user consent: the attacker cannot reach the RS with the legitimate user's authorization.

### Limits
- Composition with the ID token (#5) is separate (this model focuses on sender constraining of the access token).
- A full composition for public clients (including redirect_uri / platform binding) is a follow-up.

---

## Model #7: composition (#3 CIBA decoupled approval × #3 RAR mandate × #2 DPoP sender constraining)

`composition_ciba_dpop_rar.spthy`. The end-to-end of rust-idp's CIBA login (confidential client, DPoP-bound tokens,
authorization_details = mandate). The **CIBA-side composition** that pairs with #6 (the authorization-code-side composition).

### Properties verified (lemmas)
- `comp_resource_secrecy`: a legitimate user U's protected resource does not leak to the attacker **as long as neither the DPoP key nor the user key leaks**.
- `binding_integrity`: a token issued for (arid, m) ⇒ the user approved **exactly that** (arid, m) (the display cannot be swapped).
- `mandate_single_use`: two tokens never come from the same auth_req_id (Pending is linear).

### Verification results (Tamarin 1.12.0, measured 2026-06-09)
- `executable` verified (14 steps) / `comp_resource_secrecy` verified (12) / `binding_integrity` verified (8) /
  `mandate_single_use` verified (12). **Verified on the first try** (learning from the payload mismatch bug hit in #6, both sides were unified with `let`).
- Necessity (NEG):
  - `composition_ciba_NEG_no_cnf.spthy`: removes the RS's cnf.jkt check → `comp_resource_secrecy` **falsified** (a stolen token is
    used with the attacker's key and the resource leaks) = **DPoP sender constraining is necessary**.
  - `composition_ciba_NEG_no_binding.spthy`: removes the AS check "approved mandate = stored mandate" → `binding_integrity`
    **falsified** (with a swapped notification, the approved m′ ≠ the issued m) = **the CIBA/RAR mandate binding is necessary**.

### Premises brought out → what rust-idp does to guarantee them
| Premise (abstract) | What rust-idp does (concrete) |
|---|---|
| The user **commits to the mandate they saw** and approves (passkey signature) | The passkey signature at CIBA approval (`ciba.rs` / `webauthn.rs`) |
| The AS checks **approved mandate = the mandate of the backchannel request** | Mandate binding at the CIBA token endpoint (`ciba.rs`, matching authorization_details) |
| The token is **sender-constrained by cnf.jkt** (useless if stolen) | DPoP (`dpop.rs`, matching `dpop_jkt` in grants) |
| auth_req_id is **consumed once** | Single-use CAS in CIBA `consume_if_approved` (depends on premise A1) |
| Client authentication (on both backchannel and poll) | private_key_jwt (`client_auth.rs`) |

### Attacker model and conclusion
The attacker **can manipulate the user notification channel (swapped display) and can steal tokens**. Even so, end-to-end resource secrecy
appears **only when** cnf binding (making theft useless) and mandate binding (making swaps useless) **overlap**. Removing either one makes the NEG falsify.

### Limits
- Composition with the ID token (#5) is separate. Public clients (CIBA is normally confidential, so this applies only in limited cases) are out of scope.

---

## Model #8: composition (public client authorization code × exact redirect_uri matching × PKCE × #2 DPoP × user consent)

`composition_public_pkce_dpop.spthy` — the end-to-end of rust-idp's **public client** (`token_endpoint_auth_method="none"`,
demo-rp style). The **public version** that pairs with #6 (the composition for confidential = private_key_jwt).
The main aim is to bring out **what fills the hole** left by the lack of client authentication.

### ★ Formal verification again brought a hidden premise to light (the second case after #6)
When first modeled **without** redirect_uri binding (code sent in the clear with `Out`), `executable` stayed verified and
only `comp_resource_secrecy` was **falsified (11 steps)** = the model was sound and **a real attack** was found:
**the attacker builds `authreq(C,U,h(~v_adv))` with its own verifier `~v_adv`, gets the user to consent, and redeems the resulting code
itself to get a token bound to its own key** (a public client has no client authentication, and the attacker can choose the PKCE challenge too, so
PKCE lets it through). The only defense that stops this is **exact redirect_uri matching** (deliver the code only to the registered endpoint).
Adding endpoint control to the model (a secret handle `~ep`, never Out) and delivering the code only there makes it **verified (13 steps)**.
→ **The fix itself confirms the diagnosis** (verifying after adding redirect binding settles that the cause of the attack was the missing redirect).

### Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-06-09)
| Model | Result |
|---|---|
| `composition_public_pkce_dpop.spthy` | `executable` (13) / `comp_resource_secrecy` (13) / `code_single_use` (10) **verified** |
| `composition_public_NEG_no_redirect.spthy` (removes redirect binding, back to `Out(~code)`) | `comp_resource_secrecy` **falsified (11 steps)** = the own-key-bound token attack above |
| `composition_public_NEG_no_cnf.spthy` (removes the RS's cnf.jkt check, #2) | `comp_resource_secrecy` **falsified (9 steps)** = steals the token delivered in the clear and uses it with an own-key proof |

→ **Exact redirect_uri matching and cnf binding are each individually necessary** (removing either breaks end-to-end security). In both NEGs,
`executable` stays verified (evidence that the model is sound).

### What this model proves / does not prove (honestly)
- **Proves**: for a public client, **exact redirect_uri matching** (= control over where the code is delivered) and **cnf binding** are load-bearing.
- **Does not prove (kept as a premise)**: in this model the code reaches only the registered endpoint, so **PKCE is redundant**
  (there is no intercepted code, so the `h(v)=challenge` check does not stop a single attack). The **individual necessity** of PKCE is
  proven separately in the code-visible (interception) scenario by `oauth_code_pkce_public.spthy` + `oauth_code_public_NEG_no_pkce.spthy`.
  **Do not claim that #8 shows the necessity of PKCE** — what #8 shows is the necessity of redirect + cnf.

### The L1 ↔ L3 layer correspondence closes
The falsify in #8 shows in protocol logic **why exact redirect_uri matching is load-bearing for public clients**.
This is the **protocol-side justification** for L3 Kani's `redirect_uri_match_is_exact` (which locks in that the real code `auth_checks::redirect_uri_registered` matches byte-for-byte exactly,
with no normalization loophole):
- **L1 (#8) = why** exact matching is needed (without it, the own-key-bound token attack succeeds).
- **L3 (Kani) = whether the real code** actually guarantees that exact matching (`u==ru` exact match; an empty list does not match).

With this, "L1's premise = L3's proof obligation" closes from both sides for redirect_uri (what we noticed in #6, "redirect_uri binding is
load-bearing for public clients", #8 made explicit in a symbolic model and Kani locked in on the real code).

### Premises brought out → what rust-idp does to guarantee them
| Premise (abstract) | What rust-idp does (concrete) |
|---|---|
| The code is delivered **only to the registered endpoint** (exact redirect_uri matching) | `auth_checks::redirect_uri_registered` (exact byte match, locked in by Kani `redirect_uri_match_is_exact`) |
| The token is **sender-constrained by cnf.jkt** (useless if stolen) | DPoP (`dpop.rs`, matching `dpop_jkt` in grants) |
| User consent is **consent to that client** (passkey signature) | The passkey signature at login/consent (`webauthn.rs`) |
| The authorization code is **consumed once** | Single-use CAS in the store (depends on premise A1; expressed with Tamarin `Once`) |
| (PKCE) the verifier is secret + `h(v)=challenge` | `auth_checks::pkce_method_is_s256`. Redundant in this composition, but kept as defense in depth |

### Limits
- Phishing / swapped consent (the user consents to a fake client) is out of scope (the client is fixed to one). Redirect binding expresses
  only that "the code's **delivery target** does not pass to the attacker".
- Composition with the ID token (#5) is separate.

---

## Model #9: invitation registration link (single-use token)

`invite.spthy` — an RP that is allowed to invite asks the AS, with client authentication, to "invite E". The AS makes a token and returns it
only to the RP in the TLS response. The RP sends the link to E's mailbox, and the user sends that token and their own passkey public key to the AS to register.
The attacker can send its own requests to the AS's registration endpoint, and can also cause a used link to leak later (forwarding, a compromised mailbox).

Registration at the AS is split into 2 steps. It first checks that "E is not registered yet" (`refuse_invite_for_registered`),
and then consumes the invitation and stores the passkey. Another request can cut in between the 2 steps.

### Properties verified (lemmas)
| lemma | Claim |
|---|---|
| `executable` | An honest run (request → mail → registration) can complete |
| `invite_single_use` | Registration from one token happens only once |
| `invite_binding` | The key registered for E with the token belongs to the owner of E's mailbox (except when the link leaks, or the key of the RP that requested the invitation leaks) |

### Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-10-18)
| Model | Result |
|---|---|
| `invite.spthy` | `executable` / `invite_single_use` / `invite_binding` **verified** |
| `invite_NEG_no_singleuse.spthy` (makes `Invite` persistent, removing single use) | `invite_single_use` **falsified**; `invite_binding` stays verified |

→ **Single use is necessary**. The "refuse if already registered" check alone is not enough. A second request that cuts in between the check and
the consumption (a resend of the same request, or a request from an attacker holding a leaked link) also passes the check. The attack trace of the NEG is this race.
→ The role of single use is limited to "one token, one registration". The binding to the key owner (`invite_binding`) does not break even without single use.

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: invite.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-ICLIENT | Only confidential clients allowed to invite can request an invitation (client authentication) | `authorize_invite_client` (`web/register.rs`, allow list and refusal of public clients) |
| P-ITOKEN | The token is unguessable (Fr) | `random_token` (32 bytes from OsRng) |
| P-ISINGLE | The invitation is **consumed once, atomically** (`Invite` is linear) | `consume_email_challenge` (`registration.rs`). With the updateTime CAS delete, only the one winning request gets through |
| P-IMAIL | The link reaches only the owner of E's mailbox | The RP and the mail delivery infrastructure (outside the model; a leak is expressed by `Leak_Link`) |
<!-- /premises -->

→ Derived operational requirement: **consume the invitation token itself atomically, separately from the check** (the check alone cannot stop concurrent requests).

**Gap with the version before the fix (what this model found)**: when this model was written (main d924873), `consume_email_challenge` and
`consume_webauthn_challenge` only read with `get_doc` and then deleted with `delete_doc(..).ok()`; this was not atomic, and failures to delete were
ignored. P-ISINGLE did not hold, and the NEG version's attack trace (two requests that passed the check both register) also
happened in the code. Running two consumptions of the same token side by side on the fake Firestore, both went through all 5 times. The PR that changed this to an updateTime CAS delete
(`Firestore::take_doc`) is the guarantee for P-ISINGLE and P-CHAL, and the tests
`registration::tests::two_concurrent_consumes_of_one_invite_let_only_one_through` and
`two_concurrent_consumes_of_one_webauthn_challenge_let_only_one_through` turn red if the fix is reverted.

### Limits
- The expiry (7 days) is outside the symbolic model.
- The "refuse if already registered" check step (restriction `NotRegisteredAtCheck`) has no effect in the model. Removing it does not change the result of
  any lemma (measured 2026-10-18). Protecting the case where several invitations remain for one E is the code's job, guaranteed by the test
  `leftover_invite_cannot_replace_a_registered_passkey`. This model focuses on single use of one token.

---

## Model #10: refresh token rotation and family revocation

`refresh.spthy` — each time an RT is presented, it is marked used and a new RT of the same family is returned (rotation), and if a used RT
is presented again (a sign of theft), the whole family is revoked (refresh token rotation and reuse detection in the OAuth Security BCP).
To model theft at its worst, every issued RT is visible to the attacker (`Out`). The properties do not rely on the RT being secret; they come only from the AS's state transitions.
DPoP binding, client authentication and expiry are left out (the grants tests cover DPoP binding, and Kani covers termination of the family walk).

### Properties verified (lemmas)
| lemma | Claim |
|---|---|
| `executable` | Issuance → two rotations can happen |
| `rt_single_use` | Two rotations never happen from one RT |
| `no_rotation_after_revoke` | No rotation happens in a revoked family (auxiliary; used in the proof of `reuse_stops_the_family`) |
| `reuse_stops_the_family` | Once an already rotated RT is presented again, no rotation happens in that family afterwards |

### Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-10-18)
| Model | Result |
|---|---|
| `refresh.spthy` | all 4 lemmas **verified** |
| `refresh_NEG_no_singleuse.spthy` (makes `Fresh` persistent, removing single-use marking) | `rt_single_use` and `reuse_stops_the_family` are **falsified** |
| `refresh_NEG_no_family_revoke.spthy` (only refuses the reuse, without revoking the family) | `reuse_stops_the_family` is **falsified** (`rt_single_use` stays verified) |

→ **Both single-use marking and family revocation are needed**. Without single use, two branches of the family grow from the same RT.
Without family revocation, if the thief rotated first, then even when the legitimate side presents the old RT and the reuse is detected,
the thief can keep going with the new RT.
→ In `refresh_NEG_no_family_revoke.spthy`, `no_rotation_after_revoke` is vacuously verified (because there is no revocation action).
→ Expressing the scenario (the thief rotates first and the legitimate side presents the old RT) as a lemma gives exactly the antecedent of
`reuse_stops_the_family`. That this expression is right is shown by the counterexample trace of `refresh_NEG_no_family_revoke` (Issue → Rotate by the side
that held it first → Present of the old RT → continued Rotate with the new RT).

### Premises brought out → what rust-idp does to guarantee them
<!-- premises: refresh.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-RSINGLE | Marking an RT as used is **atomic and single use** (`Fresh` is linear) | `mark_refresh_used` (a Mutex in `store.rs`, an updateTime CAS in `firestore_store.rs`) |
| P-RFAMILY | When a used RT is presented, the **whole family is revoked**, and no RT of that family is accepted afterwards | Family revocation tombstone (#75): in the `pre.used` branch of `RefreshTokenGrant::handle`, `revoke_refresh_family` writes a tombstone to `refreshFamilyRevocations/{familyId}`, and rotation checks the tombstone with `refresh_family_revoked` both when reading and after writing, and refuses (it also refuses if the tombstone cannot be read). Walking the chain to delete is cleanup; even if some deletions are missed, the tombstone prevents use. The tombstone corresponds to `Family(F, 'revoked')` in the model. Old RTs without a familyId are not rotated. Versions before the tombstone only walked the chain to delete, and usable RTs remained because of the limit of 64, cutting off cycles, read errors and revocation between writes |
<!-- /premises -->

### Limits
- In the code, family revocation is expressed by the family tombstone (#75), which corresponds directly to the single family state in the model (`Family(F, 'revoked')`).
  Behavior after the tombstone's expiry (RT TTL + 2 days) is outside the model (every RT of that family has expired by then).
- Expiry, DPoP binding and client binding are covered by other models and tests.


---

## Model #11: composition (authorization code + PKCE + client authentication + Bearer; the shape of the main production RP)

`comp_resource_secrecy` in #6 (`composition_code_dpop.spthy`) assumes DPoP binding (cnf), and
`composition_NEG_no_cnf.spthy`, which removes cnf, breaks. The main production RP runs with the ConfidentialSecret profile (`client_secret_basic` + PKCE S256,
no PAR, no DPoP, Bearer), so #6 does not apply. #11 is a model that writes that shape as it is.
The shape with client authentication changed to private_key_jwt (without PAR or DPoP) is placed alongside as a variant with the same skeleton.

| file | Client authentication | Difference |
|---|---|---|
| `composition_code_bearer_secret.spthy` | `client_secret_basic` | The client sends the secret itself inside TLS every time. The AS holds only a hash of the secret |
| `composition_code_bearer_pkjwt.spthy` | `private_key_jwt` | The client sends an assertion with a new jti every time. The AS holds only the public key and accepts each jti only once |
| `composition_bearer_NEG_no_pkce.spthy` | `client_secret_basic` | NEG version. Removes the PKCE check at the token endpoint |

The two variants differ only in client registration, redemption, the client authentication check at the token endpoint and the leak rules; the other rules and the lemma formulas are the same.
The variants are split into files to match the existing models, which split public and confidential, and main and NEG, into files.

How the model is built (differences from #1 and #6):
- TLS to the token endpoint and the RS is expressed by encryption to the AS's public key and a response key the client makes (server-authenticated TLS).
  This is closer to real TLS than #1's "encryption to the client's key", and lets the `client_secret_basic` secret travel over the channel.
- The authorization code is sent with `Out` on the front channel (it can be intercepted). Exact redirect_uri matching is treated as the worst case where it has no effect.
- The user consents with a passkey to any request for client C that arrives on the front channel, including requests the attacker started.
- The ID token is (iss, aud=C, sub=U, nonce, at_hash) signed with the OP's key. The client checks the signature, aud and nonce.
- The RS (endpoints protected by the token, such as `/userinfo`) is Bearer. It returns the resource to whoever brings the token, with that party's TLS key.
- Four leak rules are placed: leak of the client's secret (key), leak of the record of a processed token request, leak of a Bearer token held by the client,
  and leak of the user's passkey. Which of these appear in a lemma's conditions shows what that property relies on.

### Properties shown (lemmas; verified in both variants)
| lemma | Claim | Conditions (what may leak / what must not leak) |
|---|---|---|
| `executable` | The honest flow (consent → code → token → RS) goes all the way through | No leaks |
| `intercepted_code_unusable` | Even if the code from an honest client's request is intercepted, the attacker does not learn that code's token (PKCE) | Holds even if the client's secret (key) leaks. Excludes only a leak of the Bearer token |
| `token_secrecy` | The attacker does not learn the access token and ID token the honest client received | Same as above |
| `no_injection` | A token the honest client received for request (v, n) is one the AS issued to this client for a code tied to challenge h(v) and nonce n. Codes, tokens and ID tokens from other requests cannot be mixed in | No conditions (under any leak) |
| `consent_agreement` | The user U of that token consented to exactly this request (C, h(v), n) | Excludes a leak of U's passkey |
| `client_auth_sound` | A token request the AS accepted as C was sent by C itself (resistance to impersonation). For pkjwt, per assertion: "a (jti, code) pair the AS received was made by C itself to redeem that code" | secret: as long as the secret leaks neither from the vault nor from the records. pkjwt: as long as the private key does not leak (a leak of records is not in the conditions) |
| `resource_secrecy` | The user's resource does not leak to the attacker | As long as none of the user's passkey, the client's secret (key), the records or the Bearer token leaks |

### Properties that cannot be shown (exists-trace lemmas; verified = an attack trace exists = the property does not hold)
| lemma | Variant | What it shows |
|---|---|---|
| `limit_bearer_theft_usable` | both | A leaked Bearer token can be used as-is, with the client secret and passkey still safe (because there is no DPoP) |
| `limit_secret_leak_impersonation` | secret | If the shared secret leaks, one can impersonate C and get through the token endpoint |
| `limit_logged_secret_is_reusable` | secret | If the record of a processed token request leaks, the attacker learns the secret itself (because the same value is sent every time). From there it is the same as above |
| `limit_secret_leak_resource` | secret | If the secret leaks and the user consents to a request the attacker started, the user's resource leaks (PKCE does not stop it, since it is the attacker's own verifier) |
| `limit_key_leak_impersonation` | pkjwt | If the private key leaks, one can impersonate C and get through the token endpoint |
| `limit_key_leak_resource` | pkjwt | If the private key leaks and the user consents to the attacker's request, the user's resource leaks |

`limit_logged_secret_is_reusable` was first written as one exists-trace for "record leak → someone other than C gets through the token endpoint",
but no trace came out locally after more than 2 minutes, so it was split into "learn the secret itself from the record". The link to impersonation is
shown by `limit_secret_leak_impersonation`.

### Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-11-25; one at a time on a local Apple Silicon machine)
| Model | Result | Time |
|---|---|---|
| `composition_code_bearer_secret.spthy` | The 7 properties shown (including `executable`) and the 4 properties that cannot be shown are all **verified** | about 45 seconds |
| `composition_code_bearer_pkjwt.spthy` | The 7 properties shown and the 3 properties that cannot be shown are all **verified** | about 40 seconds |
| `composition_bearer_NEG_no_pkce.spthy` | `intercepted_code_unusable` (16 steps) and `no_injection` (10 steps) are **falsified**. `executable` is verified | about 12 seconds |

The derivation check (one of the wellformedness checks) takes 3–4 seconds even locally, close to the default 5-second cutoff, so `check.sh`
runs with `--derivcheck-timeout=60`.

In a NEG version without single-use jti (`OnceJti`) (the attacker reuses an assertion leaked from the records on a different code obtained with its own request),
`client_auth_sound` is **falsified (29 steps)**. That is, `client_auth_sound` for pkjwt relies on single-use jti (P-AJTI).
However, proving all lemmas (`executable` and `client_auth_sound`) takes about 670 seconds locally and may exceed the limit of the CI tamarin job (15 minutes), so
the NEG version is not placed in formal/ (narrowed to `--prove=client_auth_sound` it takes about 265 seconds). To build it, just remove
the `OnceJti` action and restriction from `composition_code_bearer_pkjwt.spthy`. Single-use jti on the code side is covered by the test `client_auth::tests::pkjwt_rejects_jti_replay`.

→ **PKCE stops interception and injection when the client's secret has leaked**. Removing it in the NEG version breaks `intercepted_code_unusable` and `no_injection`.
In #1 we said "for a confidential client, client authentication and PKCE are redundant defense in depth", but once secret leaks are included,
the situations where PKCE works individually become clear.
→ **The difference between the two client authentication methods shows when a value that was sent leaks later**. `client_secret_basic` sends the same secret every time, so
if it stays in records (front-end logs, records on the RP side), that is the same as the secret leaking. `private_key_jwt` accepts each jti only once, so
an assertion leaked from records cannot get through (a leak of records is not in the conditions of `client_auth_sound`). If the key leaks from the vault, both break alike.
However, this assumes that a private_key_jwt client cannot get through with Basic (P-NOLEGACYSECRET).
`ClientSecretBasic::authenticate` (`src/client_auth.rs`) refuses unless the registered method is `client_secret_basic`, so
even if a hash of the secret remains on a migrated client, it cannot get through with Basic.
→ **A Bearer token can be used if stolen**. This is as specified, and preventing it is the job of DPoP (#6). In this shape, the access token's lifetime (900 seconds) and
storage on the RP side are the protection.

### Premises brought out → what rust-idp does to guarantee them

The client_secret_basic variant:
<!-- premises: composition_code_bearer_secret.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-VERIFIER | The PKCE verifier is **secret**, and the token endpoint checks `h(verifier)=challenge` (an intercepted code cannot be redeemed, and a code from another request cannot be slipped in) | `CheckPkce` (accepts S256 only). The client flag `require_pkce=true` (the ConfidentialSecret profile always sets it) |
| P-TLS | The channels to the token endpoint and the RS are **server-authenticated TLS** (in the model, encryption to the AS's public key and a response key the client makes) | TLS (Cloud Run domain mapping). HSTS |
| P-ENVSEP | Only **the production version** can use the ID token signing key (staging and production use separate keys). The model has no rule for leaking the signing key | Cloud KMS keys (`KMS_ES256_KEY`, `KMS_RS256_KEY`) and the runtime SA. Keeping the staging keys and SA separate is the deployment's job |
| P-ATSTORE | The Bearer access token **does not leak** on the client side (if it leaks, it can be used: `limit_bearer_theft_usable`) | The RP implementation (does not put the token in records or the browser). On the rust-idp side, the lifetime is 900 seconds, and revocation (`/revoke`) is accepted |
| P-CSECRET | The client's shared secret **does not leak** from the client's vault (if it leaks, the client can be impersonated: `limit_secret_leak_impersonation`) | Secret storage at the RP (Secret Manager etc.). rust-idp holds only a hash of the secret (`dcr::hash_token`) |
| P-SECRETCMP | The AS compares the **hash** of the presented secret with the registered hash (`h(cs) = hs`) | `ClientSecretBasic::authenticate` (compares `hash_token` in constant time; the plaintext is not stored) |
| P-NOCREDLOG | The `Authorization` header of the token request (the secret itself) **does not remain in records** after processing (if it does, it is the same as the secret leaking: `limit_logged_secret_is_reusable`) | rust-idp does not record the header. Depends on the record settings of the front end (Cloud Run request logs) and the RP side |
<!-- /premises -->

The private_key_jwt variant:
<!-- premises: composition_code_bearer_pkjwt.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-VERIFIER | The PKCE verifier is **secret**, and the token endpoint checks `h(verifier)=challenge` (an intercepted code cannot be redeemed, and a code from another request cannot be slipped in) | `CheckPkce` (accepts S256 only). The client flag `require_pkce=true` (the ConfidentialSecret profile always sets it) |
| P-TLS | The channels to the token endpoint and the RS are **server-authenticated TLS** (in the model, encryption to the AS's public key and a response key the client makes) | TLS (Cloud Run domain mapping). HSTS |
| P-ENVSEP | Only **the production version** can use the ID token signing key (staging and production use separate keys). The model has no rule for leaking the signing key | Cloud KMS keys (`KMS_ES256_KEY`, `KMS_RS256_KEY`) and the runtime SA. Keeping the staging keys and SA separate is the deployment's job |
| P-ATSTORE | The Bearer access token **does not leak** on the client side (if it leaks, it can be used: `limit_bearer_theft_usable`) | The RP implementation (does not put the token in records or the browser). On the rust-idp side, the lifetime is 900 seconds, and revocation (`/revoke`) is accepted |
| P-CPRIVKEY | The client's private key **does not leak** from the client's vault (if it leaks, the client can be impersonated: `limit_key_leak_impersonation`) | Key storage at the RP. rust-idp holds only the public key (jwks / jwks_uri) |
| P-AJTI | The jti of a client_assertion is accepted **only once** (an assertion leaked from records cannot be reused) | `PrivateKeyJwt::authenticate` remembers the jti until exp with `NonceStore::claim`. aud is the issuer string only |
| P-NOLEGACYSECRET | A private_key_jwt client **cannot get through with client_secret_basic** (the client in the model has no secret) | `ClientSecretBasic::authenticate` refuses with `invalid_client` unless the registered `token_endpoint_auth_method` is `client_secret_basic` (an empty value is treated the same, as the RFC 7591 §2 default). Even if a hash remains on a client moved to private_key_jwt, it cannot get through with Basic |
<!-- /premises -->

- (Attacker model) Fully controls the front channel and can intercept the authorization code (guarantee: —. Exact redirect_uri matching is treated as having no effect)
- Single use of the authorization code (P-SINGLEUSE) is not relied on by any lemma of #11, so it is not placed in #11's premise table (#1 covers it).
- User consent is the passkey signature (a premise of #4). Checking the ID token (signature, aud, nonce) is the RP-side implementation; in this model TLS and PKCE stop
  injection first, so it has no effect on its own (the effect of the ID token signature is covered by #5 `id_token.spthy`)

### Limits
- Time (the code's 60 seconds, the assertion's exp, the token's 900 seconds) is outside the symbolic model. The assertion's exp window is covered by Kani's `exp_in_window_spec`.
- The record leak (`Leak_TokenRequestLog`) is placed only after the AS has processed the request and issued the token. Leaks before processing (recorded at the front end and
  read before reaching the AS) and leaks of records of refused requests are not placed.
- In the model, consent is expressed by a passkey signature per request (`U_Consent`). In the implementation, a logged-in session (SSO) stands in for the per-request
  passkey. Session theft, and consent silently given to an attacker's request while a session exists, are outside the model.
- Swapping of the user consent screen (the user consents to a fake client) is out of scope. Clients are distinguished only by their registered name.
- Refresh tokens are out of scope (rotation and family revocation are covered by #10).
- The private_key_jwt variant (no PAR, no DPoP) is a combination that does not exist in the current DCR profiles (ConfidentialKey always adds PAR and DPoP).
  When migrating, either add a profile or decide the flags in the client record individually.

---

## Model #12: composition (authorization code + PKCE + PAR + private_key_jwt + Bearer; the AMATE shape)

A model that adds the PAR (RFC 9126) step to the private_key_jwt variant of #11. AMATE uses private_key_jwt and PAR and does not use DPoP, so
this shape was written. The client flags are `token_endpoint_auth_method=private_key_jwt`, `require_par=true`, `require_pkce=true`, `dpop_bound=false`.

| file | Difference |
|---|---|
| `composition_code_par_pkjwt.spthy` | The client deposits the contents of the authorization request (PKCE challenge, nonce, scope) at /par inside TLS, identifying itself with private_key_jwt. Only client_id and request_uri pass over the front channel |
| `composition_par_NEG_no_par.spthy` | NEG version. Removes PAR and lists the contents on the front channel (the AS issues the code with the contents that arrived over the front channel) |

Differences from #11:
- scope is placed as a representative of the request contents. #11 has no value that watches for the contents being replaced on the front channel (PKCE and nonce are checked against the client's
  own values, so replacement is covered as injection by #11's `no_injection`).
- /par identifies the client with the same client_assertion as the token endpoint. Each jti is accepted only once across the two endpoints (`OnceJti`).
- request_uri is consumed only once, when the code is issued (`PARReq` is linear). The client_id on the front channel must be the same as the client that deposited the request.
- The record leak (`Leak_TokenRequestLog`) is not placed. #11 shows that single-use jti stops record leaks.

### Properties shown (lemmas; all verified)
| lemma | Claim | Conditions |
|---|---|---|
| `executable` | The honest flow (/par → consent → code → token → RS) goes all the way through | No leaks |
| `par_integrity` | If the AS issued a code, the contents of that request (challenge, nonce, scope) are what client C itself deposited at /par | Excludes a leak of C's private key |
| `request_integrity` | A token the honest client received for request (v, n, s) is for a code the AS issued to this client with this request's challenge, nonce and scope. The scope in the response is also the same as the deposited scope | No conditions |
| `request_uri_single_use` | A request_uri becomes a code only once | No conditions |
| `intercepted_code_unusable` | Even if the code from an honest client's request is intercepted, the attacker does not learn that code's token | Excludes only a leak of the Bearer token |
| `consent_agreement` | The user U of that token consented to exactly the request (its request_uri) this client deposited | Excludes a leak of U's passkey |
| `client_auth_sound` | An assertion the AS accepted as C at /par and the token endpoint was made by C itself for that endpoint | Excludes a leak of C's private key |
| `resource_secrecy` | The user's resource does not leak to the attacker | As long as none of the user's passkey, the client's private key or the Bearer token leaks |

### Verification results (Tamarin 1.12.0 / maude 3.5.1, measured 2026-11-27; one at a time on a local Apple Silicon machine)
| Model | Result | Time |
|---|---|---|
| `composition_code_par_pkjwt.spthy` | The 8 properties shown (including `executable`) are all **verified** | about 60 seconds |
| `composition_par_NEG_no_par.spthy` | `par_integrity` (5 steps) and `request_integrity` (12 steps) are **falsified**. `executable` is verified | about 8 seconds |

→ **PAR protects the request contents from tampering on the front channel**. In the NEG version, the attacker replaces the scope on the front channel, and when the user
consents to it, the client receives a token with a scope different from what it meant to deposit (`request_integrity` breaks). PKCE and private_key_jwt
do not stop this (the challenge stays the client's own value, so redemption goes through).
→ However, PAR works only when that client does not accept requests that skip PAR (P-REQUIREPAR). Without `require_par`,
the attacker can build a request with the contents listed on the front channel, and it is the same as the NEG version. Clients moving to PAR should set `require_par=true`.

### Premises brought out → what rust-idp does to guarantee them

<!-- premises: composition_code_par_pkjwt.spthy -->
| ID | Premise (abstract) | What rust-idp does |
|---|---|---|
| P-VERIFIER | The PKCE verifier is **secret**, and the token endpoint checks `h(verifier)=challenge` (an intercepted code cannot be redeemed, and a code from another request cannot be slipped in) | `CheckPkce` (accepts S256 only). The client flag `require_pkce=true` (the ConfidentialSecret profile always sets it) |
| P-TLS | The channels to /par, the token endpoint and the RS are **server-authenticated TLS** (in the model, encryption to the AS's public key and a response key the client makes) | TLS (Cloud Run domain mapping). HSTS |
| P-ENVSEP | Only **the production version** can use the ID token signing key (staging and production use separate keys). The model has no rule for leaking the signing key | Cloud KMS keys (`KMS_ES256_KEY`, `KMS_RS256_KEY`) and the runtime SA. Keeping the staging keys and SA separate is the deployment's job |
| P-ATSTORE | The Bearer access token **does not leak** on the client side (if it leaks, it can be used: `limit_bearer_theft_usable`) | The RP implementation (does not put the token in records or the browser). On the rust-idp side, the lifetime is 900 seconds, and revocation (`/revoke`) is accepted |
| P-CPRIVKEY | The client's private key **does not leak** from the client's vault (if it leaks, the client can be impersonated: `limit_key_leak_impersonation`) | Key storage at the RP. rust-idp holds only the public key (jwks / jwks_uri) |
| P-AJTI | The jti of a client_assertion is accepted **only once** across /par and the token endpoint (an assertion leaked from records cannot be reused) | /par and the token endpoint go through the same `authenticate_client`, and the single `PrivateKeyJwt` registered in the Provider remembers the jti until exp with `NonceStore::claim`. aud is the issuer string only |
| P-NOLEGACYSECRET | A private_key_jwt client **cannot get through with client_secret_basic** (the client in the model has no secret) | `ClientSecretBasic::authenticate` refuses with `invalid_client` unless the registered `token_endpoint_auth_method` is `client_secret_basic` (an empty value is treated the same, as the RFC 7591 §2 default). Even if a hash remains on a client moved to private_key_jwt, it cannot get through with Basic |
| P-REQUIREPAR | This client's authorization requests are accepted **only through PAR** (the model has no path that lists the contents on the front channel) | When the client flag `require_par=true` is set, authorize refuses requests that do not go through request_uri with `invalid_request`. The flag is set in the client registration (the production client record) |
| P-PARSTORED | A request that comes with a request_uri proceeds **only with the deposited values** (values listed on the front channel do not override them) | If the request_uri is a PAR urn, authorize replaces the request with the stored values read by `par::peek` |
| P-PARBIND | A request_uri can be used **only by the client that deposited it** (even if the front-channel client_id differs or is omitted) | authorize compares the client that made the PAR with both the front-channel client_id and the client the code is addressed to, taken from the deposited values. /par also refuses if the client_id in the body differs from the authenticated client |
| P-PARONCE | A request_uri is consumed **atomically, only once**, when the code is issued (`PARReq` is linear) | `issue_code` removes it with `par::consume` (`take_doc`), and does not issue a code if it cannot be removed |
| P-PARFRESH | A request_uri is **unguessable** (Fr in the model) | `par::create` takes 32 bytes from the OS random source. The expiry is 60 seconds, checked when the request reaches authorize (`par::peek`) |
<!-- /premises -->

### Limits
- The request_uri expiry (60 seconds), the assertion's exp and the token's 900 seconds are outside the symbolic model.
- In the model, consent is expressed by a passkey signature per request (same as #11). How scope is shown on the consent screen is out of scope.
- JAR (a request object inside PAR) and DPoP binding in PAR (`dpop_jkt`) are out of scope. The AMATE shape does not use them.
- Refresh tokens are out of scope (covered by #10).

---

## Roadmap status
**#1 ✅ #2 ✅ #3 ✅ #4 ✅ #5 ✅ #6 ✅ #7 ✅ #8 ✅** — every model is verified with Tamarin 1.12.0, and the necessity of each premise is also
demonstrated by the falsify of a NEG variant. Each model produced one set of "attacks it prevents + premises it needs (→ operational requirements for rust-idp)".
Compositions #6 (confidential authorization code side), #7 (CIBA side) and #8 (public authorization code side) show that end-to-end security appears
**only when** several defenses **overlap**. #6 and #8 are also real examples of formal verification bringing hidden premises (consent binding, exact redirect_uri matching)
to light (#8 made the load-bearing role of redirect binding explicit in a symbolic model, closing the layer correspondence with L3 Kani's redirect lock).

---

## L3: the code ↔ model bridge (Kani 0.68.0 / CBMC)

Tamarin (L1) shows that if the premises hold in the symbolic model, the properties hold. But **whether the real code actually guarantees those premises**, and
**whether there are implementation-specific pitfalls the symbolic model does not see (such as integer overflow)**, cannot be told at L1. Bounded model checking with Kani
(L3) fills this gap. The harnesses live in `#[cfg(kani)] mod kani_harness` (`src/kani_harness.rs`) and are excluded from normal builds and tests.

```sh
cargo install --locked kani-verifier && cargo kani setup
cargo kani                       # all harnesses
cargo kani --harness exp_in_window_spec
```

### Verification results (Kani 0.67.0 / CBMC, measured 2026-06-09)

| Harness | Proposition verified | Result |
|---|---|---|
| `exp_in_window_spec` | `exp_in_window(exp,now,max)` **does not panic** for any i64 (no overflow, thanks to saturating_add), and matches its definition `ok ⇔ now<exp≤now+max` | ✅ 4/4 checks |
| `jti_ttl_is_bounded` | For an accepted exp, the jti TTL = `exp-now` is **bounded to (0, 3600] and does not overflow** | ✅ SUCCESSFUL |

### What the bridge means (Tamarin premise → real-code predicate machine-checked by Kani)

| Tamarin side | What guarantees it on the Kani side |
|---|---|
| The **time-validity** half of the freshness of #1's client_assertion (the non-replay half is carried by the single-use jti store and is not covered by this harness) | `exp_in_window` (`client_auth.rs`) puts the window check in one place, and Kani proves no overflow and agreement with the definition for all i64 |
| The window for remembering jti is bounded (otherwise unbounded retention growth / TTL overflow) | `jti_ttl_is_bounded` machine-guarantees `exp-now ∈ (0,3600]`. **exp_in_window is placed as a load-bearing premise that makes the single-use jti defense sound and bounded** |

→ **Kani closed, on the real code, the blind spot where the symbolic model does not see arithmetic (TTL overflow from a far-future exp / unbounded growth of jti retention)**.
This fulfills one instance of "L1's premise = L3's proof obligation".

### Additional bridges #1–#4 (2026-06-09) — separating the levels honestly

Examining the four candidates against the real code, how well Kani works split on **whether the Tamarin premise is a "comparison (`==`)" or a "conversion/parse"**.
Comparisons are exact by language semantics, so Kani only gives a **regression lock** (close to a tautology); conversions are a **real verification surface** for panics/correctness.
Rather than listing the four side by side as equally "verified", we honestly distinguish what each one gives.

**Honest conclusion: none of the four actually found a latent bug**. #1/#2/#4 are "regression locks that fix in place something already safe", and #3 is a layer assignment (outside Kani's reach).
In particular, #4 was first estimated as "real bug hunting", but **that was an overestimate**: `strip_query_fragment` uses `str::find`, and since `str::find`
has the contract that it **returns a character boundary**, `&u[..end]` structurally cannot panic (a crash case cannot be built even if you try). The safe idiom was already
in place, and Kani only confirmed "it indeed does not happen". **Because of this misestimate, time was wasted on state explosion in a symbolic search for
a crash that could not happen** (kept as a lesson). → Where Kani really becomes bug hunting is **conversion code** that does raw byte index arithmetic,
`unsafe` or bit operations instead of safe APIs (`b64url` / thumbprint); strip_query_fragment was not that.

| Bridge | Real code | What Kani gives | Harness / result |
|---|---|---|---|
| #1 exact redirect_uri matching | `auth_checks::redirect_uri_registered` (`iter().any(\|u\| u==ru)`) | **Regression lock**: fixes that matching is an exact byte match with no normalization loophole (`match ⟺ a==b`, an empty list does not match). Breaks if normalization slips in later | `redirect_uri_match_is_exact` ✅ |
| #2 PKCE S256 | `auth_checks::pkce_method_is_s256` (`method.unwrap_or("plain")=="S256"`) | **Regression lock**: fixes that only `m` exactly `Some("S256")` is accepted = no downgrade to None/plain/different case | `pkce_method_no_downgrade` ✅ |
| #3 single-use authorization code | Single-use CAS consumption in the store (Firestore `take_code`) | **Outside Kani's reach** (see below) | — |
| #4 DPoP htu normalization | `dpop::strip_query_fragment` (`&u[..u.find(['?','#'])..]`) | **Regression lock** (first misestimated as "bug hunting"): since `str::find` returns a character boundary, `&u[..end]` could never panic in the first place. Fixes that the safe idiom (`str::find` + slice) stays in place, and detects dangerous refactors such as switching to raw indexes (the input is bounded as described below) | `strip_query_fragment_safe` ✅ |

**#3 is not "skipped" but a layer assignment**: single use of the authorization code depends on **the atomicity of Firestore's distributed CAS**. Kani is a **single-process bounded model checker**, and
the atomicity of a distributed store is outside its reach (it cannot see it). This obligation is already fulfilled by **L1 (Tamarin's `Once` = verified in #1)** and **L4 (the regression test
`store::tests::contract::code_reuse_revokes_issued_tokens`)**. Making explicit "which premise is the responsibility of which layer" is the very aim of this exercise.

**Why it cannot panic (the core of #4)**: `strip_query_fragment` uses `end = u.find(['?','#']).unwrap_or(u.len())`.
`str::find` has the contract that it scans **by character** and returns the **byte position of the start** of the matching character, so `end` is **always a character boundary** (`u.len()` is also a boundary).
Therefore `&u[..end]` structurally never splits a character in the middle and cannot panic. A crash case where "the delimiter splits a multi-byte character" is
**impossible to construct** through `str::find`. Kani's role is to reconfirm this safety = a **lock**, not to find latent bugs.

**Coverage boundary (no silent cap)**: even so, running `find` on a symbolic string makes the pattern matcher's UTF-8 decoding
explode in states (in this 8GB environment, fully symbolic UTF-8 does not converge). So the input was bounded to `"é<tail>"` (the leading 2-byte character `é`
fixed as a concrete value, `tail` a symbolic byte over the whole ASCII range), and we verified that when `tail` is `?`/`#` it is cut at `&u[..2]` (right after `é` = a multi-byte boundary).
**We state clearly that this is not a full proof for any leading character length and any string length** (by the contract above it is safe for all inputs anyway, so this is a confirmation).

### Candidates for the next bridges
JWK thumbprint (RFC 7638 canonicalization = a **conversion**, so a real Kani surface), `b64url` (bit operations, alphabet/padding = conversion),
id_token `aud`/`nonce` matching (comparison = lock). Comparisons get locks; conversions/parsing get panic/correctness checks. New bridges are sorted by this same rule.
