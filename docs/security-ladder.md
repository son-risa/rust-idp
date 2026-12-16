# The authentication security ladder — rust-idp's threat model and map for formal verification

This note stacks authentication systems into stages 0 to 5 by "structural complexity", and for each stage sets out
**which attackers appear, which mechanisms answer them, and which premises they stand on**.
It explains stage by stage why rust-idp (a FAPI2-grade OP) has the mechanisms it has, and serves as a map for
the real goal: **formal verification (making premises explicit)**.

## How to read this note (the most important principles)

1. **A mechanism exists only to answer an attacker.** At stage 0, with no attacker, there are zero mechanisms.
   Whenever you wonder "why is this mechanism here?", always ask **"which attacker does it answer?"**
2. **"Secure" is not a single checklist.** It is the **sum** of the attacks against every box and every boundary
   of the system. One mechanism answers only the attackers of its own box (there is no silver bullet).
3. **A few "atoms" reappear in larger forms each time the structure grows.** Security is not a thousand
   scattered rules but a recombination of a few atoms.
4. **The fully honest form of a claim**: "**Property Z holds against attacker X under premise Y**".
   "Secure" is nothing more than a collection of these triples (Z, X, Y). Writing them down is formal verification.

## The reappearing "atoms"

| Atom | Meaning | First appears |
|---|---|---|
| Secret | Something only the person knows/has | Stage 1 |
| Unguessable | Cannot be produced by guessing | Stage 1 |
| Hash at rest | Nothing usable comes out even if the store leaks | Stage 1 |
| Single use / freshness | Only once; recorded replays do not work | Stage 2 (birth) → Stage 4 (authorization code) → Stage 5 (mandate) |
| Binding | Works only for the right origin/party/key/operation | Stage 3 (origin) → Stage 4 (PKCE, DPoP, aud) → Stage 5 (binding message) |
| Scope | Only as much as was allowed | Stage 4 |
| Channel confidentiality | Does not leak on the wire | Stage 2 |
| Authentication | Is it the same person? | Stage 1 onward (reused at every stage) |
| Consent | The user explicitly allows it | Stage 4 |

---

## Stage 0: a world with nothing to protect yet (the starting point)

- **Structure**: one person, one device, no sharing, no network.
- **Attacker**: none.
- **Properties to protect / mechanisms / premises**: none (there is no one to protect against). The device physically belongs to you alone.
- **Key point**: the point with zero security mechanisms. From here, each time one step of structure is added, one more attacker appears and one mechanism is born.

## Stage 1: one device, several people (a shared physical device, no network)

Use cases: a shared PC at home or school, the terminal part of a bank ATM.

- **Structure**: several people use one device. To tell who is who, each person holds a secret (a password or similar).
- **New attackers**: other users of the same device, people looking over your shoulder, people with physical access.
- **Properties to protect**: only the person can act as themselves. Others cannot impersonate them.
- **Mechanisms + premises**:
  - A secret that is hard to guess (premise: unguessable)
  - Stored as a fingerprint (hash) (premise: reading the store does not reveal the original secret)
  - Comparison does not leak either (constant-time comparison)
  - Limit on attempts (lockout)
- **The "what is needed" of stage 1 is a set of five**: authentication + session lifetime (auto-lock/logout) +
  isolation (per-user OS permissions = authorization) + device trust (TCB) + physical (disk encryption/tamper resistance).
  → Authentication alone is not enough even within stage 1.
- **Key point**: even with no network, "secret, unguessable, hash at rest, attempt limits" are needed. These are the atoms of authentication.
  "Single use" is not needed yet (there is no wire yet to record and replay on).

### Note: the ATM sits between stage 1 and stage 2
The ATM's **terminal** is stage 1 (a shared physical device: skimmers, warm sessions, physical tampering), but
its **authentication architecture** is stage 2 (captured data flows over the wire and is matched against a central template).
OKB storing palm-vein data on a server and matching it each time is a stage 2 phenomenon. **Real systems span stages**.

## Stage 2: native app + dedicated server (a wire is added)

- **Structure**: the device (app) and a distant server are connected by a wire. Secrets and data leave the device and cross the wire.
- **New attackers**: those on the wire (man in the middle) — eavesdropping, tampering, recording and replaying, impersonating the server.
  Also the **distant server itself**, where data gathers (insiders, compromise, the central DB as a single target).
- **Properties to protect**: secrets do not leak on the wire / the other party is the real server / nothing is rewritten / old exchanges do not pass / a leak of the central store is not fatal.
- **Mechanisms + premises**:
  - TLS (encryption + server authentication). **Premise: trust the CA that vouches for the certificate** (the first appearance of "trust is transitive and only as strong as the weakest link").
  - **First appearance of single use / freshness**: the server issues a throwaway random value (challenge/nonce) each time, and rejects recorded old responses.
  - Session tokens (no need to send the password every time). "What if it is stolen?" foreshadows sender binding in stages 3/4.
  - The central store uses hashing/encryption, keys in an HSM, and cancelable biometrics for biometrics. **Premise: trust a distant server run by someone else**.
- **Key point**: just adding one party, "the wire", calls for an encrypted channel, server authentication (CA), and **the first appearance of single use**.

## Stage 3: over the network through a browser (web apps)

- **Structure**: the user goes through a shared runtime called the **browser**. The browser "runs code from many sites at once", "attaches cookies automatically", "executes scripts", "hops around via redirects", and "the front end is on the user's machine = modifiable".
- **New attackers**: malicious pages in another tab/site (CSRF), injected scripts (XSS), redirect hijacking (open redirect), the front end itself (untrusted).
- **Properties to protect**: other sites cannot act on your behalf / sessions cannot be stolen / the return address is only a registered value / no secrets on the front end.
- **Mechanisms + premises**:
  - Cookie hygiene: `HttpOnly`/`Secure`/`SameSite` (rust-idp's `finalize_login`) + the state parameter.
  - XSS countermeasures: output escaping + CSP + keeping secrets where JS cannot touch them.
  - **Exact redirect_uri match** (rust-idp's `CheckRedirectUri`).
  - Distrust of the front end: authorization is completed on the server side. **Premise: trust the browser's same-origin policy (SOP)**.
- **Key point**: the browser's "helpfulness" is itself the attack surface. The property of "carrying parameters through redirects" becomes the soil for code interception in stage 4.

## Stage 4: allowing a third-party app API access (the birth of OAuth) — rust-idp's home ground

Analogy: a car's valet key (hand over a limited, temporary permission; do not hand over the master key = the password).

- **Structure**: a **third party (the client)**, which is neither you nor your server, accesses the server on your behalf.
  The delegation triangle: resource owner (you) / client / authorization server + resource server.
- **New attackers**: partly trusted third parties (malicious/sloppy/over-requesting), client impersonation, token theft (bearer), authorization code interception, consent phishing/excessive scope, mix-ups (confused deputy).
- **Properties to protect**: only the consented scope, with an expiry, revocable / the password is never shown / stolen tokens are useless to others / intercepted codes cannot be exchanged / the right party and the right resource.
- **Mechanisms + premises (summoned per attacker)**:
  - **Tokens** instead of passwords (scope/expiry/revocation).
  - **Authorization code flow**: authentication (passkey) + consent at the authorization server → a throwaway **authorization code** (= stage 0's single use takes the lead role) → exchanged for tokens server to server.
  - **PKCE** (against code interception. rust-idp `CheckPkce`).
  - **Sender binding (DPoP/mTLS)** (against token theft).
  - **Client authentication (private_key_jwt/secret) + exact redirect match** (against impersonation).
  - **aud/resource binding + issuer identification** (against mix-ups).
  - **PAR + JAR** (against tampering with parameters in the browser URL).
  - **OIDC**: ID token (signed identity claim + aud binding + nonce).
  - **Premises**: the authorization server enforces consent/scope correctly. The client and server have registered with each other beforehand (→ **DCR**).
- **Key point**: for the first time, authority is handed to "a party that is neither you nor the server". Nearly all of OAuth/FAPI is a machine for making this delegation
  scoped, time-limited, revocable, resistant to theft/interception, and aimed at the right party/resource.
  The authentication of the lower stages does not go away; it is reused. **FAPI2 = a hardened version of stage 4** (makes PAR/PKCE/sender binding mandatory and forbids the weak options).

## Stage 5: delegation where approval is decoupled (CIBA)

Analogy: approving "Someone is trying to log in/pay in your name. Approve?" on the phone in your hand.

- **Structure**: the one who makes the request (the consumption device: call center/payment terminal/backend) and the one who approves (you, on the authentication device = phone) are **on separate devices, not connected by browser redirects**. The client requests over the back channel → `auth_req_id` → polling.
- **New attackers**: social engineering that exploits "you cannot see what you are approving" (getting you to approve the attacker's operation), push bombing/fatigue (sending requests to the phone without authentication), result interception (auth_req_id), time gaps, a hostile consumption device.
- **Properties to protect**: only what was intended gets approved / only you can approve / no flooding or steering with requests you did not start / authority is single-use, scoped, time-limited / results go only to the legitimate client.
- **Mechanisms + premises**:
  - **binding message** (a human-readable description shown on the phone) + **authorization_details/mandate (RAR)** (rust-idp's `authorization_details`/`mandate_consumed`).
  - Strong authentication on the authentication device (passkey approval = reuse of stages 1–3).
  - **Rate limiting** (rust-idp `ciba_rate`, per (client, account)) + registered client authentication is required to initiate.
  - Token polling also requires client authentication + **auth_req_id is unguessable and single-use**.
  - The mandate is single-use + scoped + time-limited (CAS on `mandate_consumed`, `/oauth/mandate/consume`).
  - **Premise: the binding message is displayed faithfully, and the user actually reads it** (the human as the weakest link).
- **Key point**: "who requests" and "who approves" are separated. Because the visible link between request and approval is cut,
  the approval is **re-bound to that specific operation** (binding message + mandate) and **bounded by time and count** (single use, expiry).
  It is stage 4's delegation **with the browser removed and decoupled approval added**.

---

## Two cross-cutting axes (lenses that apply to every stage)

### Axis A: is the user an ally or an adversary? (delegability)
- **Ally** (wants to protect the information): the user's interests match those of the defender. The person keeps their secret.
- **Adversary** (proxy attendance, exams, KYC, subscription sharing, DRM): interests conflict. The person willingly hands over their credentials.
- Reordering the three factors by **delegability**: knowledge = can be handed over, possession = can be handed over, **biometrics = hard to hand over (non-delegable)**.
  → For requirements of the form "stop the person from having someone else act for them", only non-delegable biometrics work.
- Even biometrics cannot close it fully, though (presenting a fake, showing your face only at the start and then leaving). Attendance is not about "identity" but
  "**having been there the whole time and doing the work**" = harder than a moment's identity → non-delegable biometrics + liveness + continuous checks +
  **an institutional backstop (detection + penalties)**. Problems where the user can be the adversary do not end with technology alone.

### Axis B: do you carry your credential, or does only your body come?
- The dividing line is "do you carry your own credential / does only your body come":
  - **passkey**: carry the device (key) → the server holds only the public key, biometrics stay local, no central storage.
  - **Card-based vein (match-on-card)**: carry a card → the template is inside the card.
  - **Cardless vein (OKB)**: only the body → central template storage + remote matching are **forced**.
- This axis decides "**what flows over the wire and what piles up centrally**", and even "**whether it can be an open standard at all**".
  passkey/FIDO could be standardized cleanly because only public keys are exchanged. Body-only, central systems are tightly coupled to vendors, and
  aggregating biometrics is regulated, so they are hard to standardize, and **there is no FIDO-grade open standard** (IEEE 2410/BOPS is niche,
  and has moreover evolved toward avoiding permanent server storage). Central biometrics run in a standard way almost only in national IDs (Aadhaar and others).

---

## Authentication (AAL) vs identity assurance (IAL) — two orthogonal layers

- **Authentication**: "Is this the same 'person' who registered before?" Every time. It does not say who they are in the real world.
- **Identity proofing/assurance**: "Who is this in the real world, and how sure are we?" Once, at registration.
- **NIST SP 800-63** separates it into three: **AAL** (authentication strength) / **IAL** (identity confidence) / **FAL** (federation assertion strength).
  **IAL and AAL are orthogonal** (high AAL + low IAL and low AAL + high IAL are both possible) → declare them separately.
- **A passkey proves "the same person" perfectly but proves nothing at all about "who they are".** The two are independent.

### The identity lifecycle (box by box)
1. Identity proofing (registration) = IAL ← rust-idp is thin  2. Binding the credential (watch for takeover at registration)
3. Authentication (every time) = AAL ← rust-idp is strong  4. Authorization  5. Federation = FAL  6. Recovery/revocation (tends to be the weakest)

### Where rust-idp is now, and future extensions
- Now: **strong AAL** (passkey, DPoP, `auth_time`. Login does not require UV, so `acr` is not issued. Step-up authentication is not supported) / **IAL about 1** (email reachability check + self-asserted claims).
- **Extension A (top priority, almost no code)**: state the assurance level of each claim explicitly (email = control verified / name = IAL1).
  This is "making premises explicit" itself = the actual work of formal verification.
- Extension B: carry "verified" in structured form with OIDC4IDA `verified_claims`.
- Extension C: take in high-IAL credentials (My Number/JPKI or VC). **passkey = everyday authentication, My Number = one-time identity proofing**.
  The Digital Agency's "Digital Authentication App" offers the OIDC authorization code flow, so rust-idp only needs to connect as an RP (the code is straightforward).
  **The real barriers are not code but eligibility and review / regulatory responsibility / whether it is needed now at all**.
- Extension D: step-up "identity" assurance (the mirror image of the existing step-up authentication).
- Extension E: assert to others as an identity-proofed IdP, with FAL.

---

## Federation and DID/VC (two shapes of trust)

- **OIDC/SAML federation (IdP-centric, star shape)**: the IdP is asked every time and asserts the identity on the spot.
  The IdP knows every destination. rust-idp **already speaks this protocol** (ID token/discovery/JWKS).
  The real steps into federation are (a) RPs of other organizations trust rust-idp, (b) rust-idp trusts Google and others.
- **DID/VC (holder-centric, triangle Issuer→Holder→Verifier)**: keep a signed credential in a wallet and just present it.
  The issuer is not asked and does not know the destination. Selective disclosure is possible. Identifiers (DIDs) are not issued centrally.
  - An honest caution: **"decentralized" does not remove the trust anchor; it only moves it** (the verifier needs a list of which issuers to trust).
    The flip side of self-sovereignty = key management and recovery are your own responsibility (losing the key = losing the identity). Less mature than OIDC, but EUDI/mDL are forcing implementations.
  - OAuth/OIDC knowledge mostly carries over (the bridge = **OID4VC/OID4VP**, also adopted by the EUDI wallet).

---

## Where rust-idp sits, and what was done in this session

- rust-idp **lives in stages 4–5 and is built on top of all of stages 1–3**. FAPI2 = a hardened version of stage 4.
- Mapping this session's work to stages:
  - **Controlled DCR (PR #12/#16/#17/#18)**: the trust boundary of client registration in stage 4. IAT single use (stage 0's single use),
    resolve_client, /oauth/register, rate limiting, revoke-client. Verified e2e in production.
  - **Non-core cleanup (PR #19)**: removes the weak options of stage 4 (client_secret_post and others) = reducing optionality = shrinking the area to prove.
    fido/ (the real passkey verification core) was excluded.
  - **Real CIBA e2e**: verified stage 5 end to end (backchannel → passkey approval in the app → token + id_token issued).

## Connection to formal verification (the real goal)

This ladder itself is **a map for formal verification**. Each stage = each "box" has its own attackers, mechanisms and premises.
"Making premises explicit (Extension A)" means writing down, for each box,
**"Property Z holds against attacker X under premise Y"**, one at a time.

- The seed is already there: the spec "**a voucher is good only once (single-use consumption)**" written at stage 0.
  - Property Z = at most one successful redemption per voucher.
  - Premise Y = (A atomic consumption) + (D single store) are the core. B gives it meaning. C is a different property (leak resistance).
  - This can be raised step by step: property test (Haskell/QuickCheck) at stage 1 → Alloy at stage 2 → Lean at stage 3.
- Next step: write down each of rust-idp's properties (single use, exact redirect match, PKCE binding, sender binding, single-use mandate…)
  in this triple form on one sheet.

---

## Verification architecture (three families of tools and the "layered stack of premises")

### Three families of tools (each answers a different question)
| Family | Question | Attacker | Representative |
|---|---|---|---|
| A Symbolic protocol verification | Is the protocol logic sound? | Built in (Dolev-Yao) | **Tamarin**, ProVerif, Verifpal |
| B Computational (cryptographic) proofs | Is the cryptographic construction secure in probabilistic/computational terms? | Probabilistic | CryptoVerif, EasyCrypt |
| C General-purpose modeling/proof | Arbitrary invariants and state | Your own | Alloy, TLA+, Lean/Coq, (real code: **Kani**/Creusot/hax) |

Quick guide to the main tools: Alloy (★/bounded/counterexample diagrams), Verifpal (★★/introductory), TLA+ (★★/concurrent invariants), ProVerif (★★/unbounded automatic),
Tamarin (★★★/unbounded, stateful, serious protocol proofs), Lean/Coq (★★★/general hand proofs), EasyCrypt (★★★★/crypto), Kani (★★/real Rust, bounded).

Four axes to distinguish: **symbolic vs computational** / **bounded vs unbounded** / **attacker built in vs your own** / **model vs real code**.

### The layered stack of premises (the structure of rust-idp's overall security claim)
Overall claim = the conjunction of all layers. Each layer has its tools and "explicit premises", and **the layers are bridged by hand**.

| Layer | Tool | What it yields / premises |
|---|---|---|
| Protocol logic | **Tamarin** | Derives the attacks prevented + abstract premises (channel confidentiality, single use, fresh nonce, binding…). **Assumes ideal crypto** |
| Code = model | **Kani (local) + manual mapping + tests** (later hax/DY*) | The gap remains as **explicit, manually discharged premises** (no automatic bridge) |
| Primitives | (external) HACL*/audits | Only partly machine-proved. ECDSA and others rely on trust + audits |
| Implementation | Audits + RUSTSEC monitoring + `subtle` and others | Side channels and implementation bugs are **premises to monitor** |
| RNG and keys | CSPRNG, Cloud KMS | rust-idp partly satisfies these |

### The Tamarin↔Kani bridge (there is no sound automatic bridge)
- The two are separate worlds: Tamarin = an abstract model (messages, roles, symbolic crypto); Kani = concrete Rust functions (bytes, bounded inputs).
- The bridge is a **manual mapping**: **Tamarin's assumption = Kani's proof obligation** (for example, Tamarin assumes "the code is single-use",
  and Kani proves "consume is single-use (if the store is atomic)" to discharge the assumption). Each transition guard of the model is
  mapped to a Rust function in the implementation, and a person argues that "the composition of the local checks implements the transition", backed up by tests.
- **The model–implementation gap = where the "formally verified, yet hacked" stories live**.
- Rust-specific frontier: **hax (Rust→ProVerif/F*)** / **DY* (code = model in F*)**. Research grade, F*-centric, specialized.

### Crypto is a premise (but made explicit)
- Symbolic verification **assumes ideal crypto** (signatures cannot be forged without the key, and so on) = the right place to draw the line. It does not prove the crypto itself.
- **It is not "all proved in CryptoVerif/EasyCrypt"**: HACL*/Project Everest verify some implementations in F*.
  Meanwhile, ECDSA (ES256) has no clean proof in the standard model, and RustCrypto's p256/rsa and others are audited but not machine-proved.
  Lesson: a timing side channel (Marvin family) was reported in the rsa crate — even when the algorithm is sound, implementations have bugs.
  "No vulnerabilities in the library" is **a premise that has been broken before, to be stated explicitly and monitored** (RUSTSEC tracking).
- Implementation-level crypto premises: constant-time comparison (rust-idp handles it with `subtle`), nonce/RNG, key management (rust-idp uses Cloud KMS).

### Can Tamarin "cover everything"? (an honest answer on scope)
- What Tamarin produces exhaustively is **the protocol-layer premises (for the properties stated) (of the flows modeled)**.
- But there are two limits:
  1. **Layer limit**: crypto implementations, the code gap, operations/humans (Firestore atomicity, KMS, rate limiting, people reading the binding message) are
     outside Tamarin. These are filled by the tools of other layers and by stating them explicitly. Tamarin = the most important, but **one layer**.
  2. **Property-completeness limit**: Tamarin only yields the premises of **the properties stated**. "Did we state every property?" is a human judgment.
     → The tool for that judgment is **this ladder (the threat model)**. Each stage/box becomes a checklist of "properties to state".
- Hence **coverage = the ladder (coverage of properties) × Tamarin (deriving premises per property) × the other layers**. Tamarin is a necessary factor, not the whole.

### Tamarin modeling roadmap (rust-idp, toward coverage step by step)
Each model yields "the attacks prevented + the premises needed". Build them up in order:
1. **Authorization code + PKCE + PAR → token** (the core of delegation): properties = issued only to the legitimate client/authenticated user, single-use code,
   PKCE binding, exact redirect match. Surfaced premises: code unguessable + single-use, verifier secret + bound, client authentication, TLS channel.
2. **DPoP sender binding**: properties = the token is bound to the DPoP key, a stolen bearer is useless, the proof is fresh (htu/htm/jti single use).
   Premises: DPoP key secret + generated each time, jti single use, the RS checks cnf.jkt.
3. **CIBA + RAR mandate**: properties = issued only after the legitimate user approves "that specific request", mandate single-use and not extendable,
   results only to the initiating client. Premises: binding message displayed faithfully + **the user reads it**, auth_req_id unguessable + single-use, client authentication (initiation + poll).
4. **WebAuthn user authentication**: properties = only the legitimate user produces a valid assertion, origin binding (anti-phishing), fresh challenge, signcount (anti-clone).
   Premises: challenge unguessable + single-use, rpId/origin binding faithful, authenticator key secret.
5. **OIDC ID token**: properties = unforgeable, aud binding, fresh nonce. Premises: signing key secret (KMS), nonce single use.
6. **Composition**: cross-cutting properties, such as using at the RS a token issued by CIBA × DPoP-bound × RAR mandate (composition is a different beast, and the hardest).

Note: in Tamarin, **one model = one flow/property**. "Everything in one giant model" is unrealistic; we get closer to coverage
by **building up per property** as above. Each model is a `.spthy` of tens to a hundred lines; a serious composition proof takes experts months to years (even the FAPI WG's analysis covers only auth code and CIBA).
On macOS, run with `brew install tamarin-prover`. Iterate: write a model ↔ run it and look at the counterexamples/proofs.
