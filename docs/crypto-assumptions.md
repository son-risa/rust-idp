# Scoping the crypto premise (A4): what is assumed and what can be proved

This raises premise **A4 (correctness of the crypto/encoding libraries)** of the [Zero Trust self-assessment](./zero-trust-assessment.md)
from "a blind assumption" to "**an assumption with its grounds and remaining gaps made explicit**". This is the **start** of backlog#4 (L2 crypto, CryptoVerif/EasyCrypt).

> **An honest preface**: CryptoVerif / EasyCrypt are tools that prove the **design security of primitives/protocols** (such as the EUF-CMA of ECDSA)
> computationally. They are **not tools for proving that the implementation in a Rust crate is correct**. That belongs to hax/Aeneas,
> audits and test vectors. This document "splits A4 into three different gaps and assigns existing results and the right tool to each";
> it is not a machine proof itself. We do not make fake proofs.

## Why A4 is load-bearing

L1 (Tamarin) abstracts signatures as symbolic functions that are **perfectly unforgeable** (`verify(sign(m,k), m, pk(k)) = true`, and
`sign` cannot be produced without knowing the key). This abstraction holds in reality only when **the actual signature scheme satisfies EUF-CMA**.
Likewise, the uniqueness of hashes (thumbprint/at_hash/PKCE) depends on the collision resistance and ROM-like properties of SHA-256.
In other words, **if A4 breaks, the premises of every L1 lemma break**.

## Breaking down A4: primitive × required security × where it is relied on

| Primitive (crate) | Required security notion | Where rust-idp relies on it |
|---|---|---|
| **ECDSA P-256** (`p256` 0.13) | EUF-CMA (existential unforgeability under chosen-message attack) | id_token (ES256) signing, private_key_jwt client authentication, DPoP proof, WebAuthn ES256 verification |
| **RSASSA-PKCS1-v1_5** (`rsa` 0.9) | EUF-CMA + **constant time** (when the private-key operation is in-process) | id_token (RS256) signing (for RS256 clients). Signature verification uses only the public key. → scope in (c-1) |
| **EdDSA Ed25519** (`ed25519-dalek` 2) | EUF-CMA | Verification of WebAuthn Ed25519 authenticators |
| **SHA-256** (`sha2` 0.10) | Collision resistance + ROM/PRF-like properties | JWK thumbprint (RFC7638), at_hash, PKCE S256, nonce/jti derivation |
| **base64url** (`base64` 0.22) | (Not a security notion) correctness as a **bijective encoding** | Wire representation of JWS/JWT, JWK and thumbprint |
| **Constant-time comparison** (`subtle` 2 `ct_eq`) | **Timing independence** (a side-channel property) | client_secret comparison and similar |

## Three different gaps (the heart of this document)

The "correctness" of A4 is really **three separate things**, each with a different tool. Lumping them together leads to misunderstanding.

### (a) Design security of the primitives — the domain of CryptoVerif/EasyCrypt/the literature. **Largely established**.
- **ECDSA EUF-CMA**: proved under standard idealizations (generic group model / bijective ROM) (a widely cited result).
- **RSASSA-PKCS1-v1_5**: EUF-CMA has been argued under the RSA assumption (the proof is cleaner for PSS; v1_5 is "believed secure" under conditions).
- **EdDSA (Ed25519)**: EUF-CMA has been proved (the analysis by Brendel et al.).
- **SHA-256**: no collision or preimage attacks are known, and it can be cited as a ROM/CR assumption in the standard way.
- EasyCrypt has a track record of verifying many schemes, and CryptoVerif of verifying real protocols (TLS 1.3, Signal and others) computationally.
- → **This gap lets A4 move beyond blind assumption by "citing established results from the literature"** (re-proving them in rust-idp has little value).

### (b) Implementation correctness of the Rust crates — **outside CryptoVerif's scope**. The domain of hax/Aeneas/audits.
- "Does the p256 crate implement ECDSA *correctly* (no bugs in curve arithmetic, nonce generation, point validation)?" is a separate question from (a).
- The right tools: extract the security core with **hax** (Cryspen, Rust→F*/ProVerif) or **Aeneas** (Rust→Lean) and prove functional correctness,
  or rely on the crate's own test vectors (NIST CAVP and others), fuzzing and audits.
- Current assurance: RustCrypto/dalek are widely used and have test vectors and continuous CI. cargo-deny (SHA pinning) audits the supply chain.
- → **rust-idp states this as "relies on the crates' audits/test vectors", with deeper work done separately with hax** (large scale).

### (c) Side channels (constant time) — separate again. The domain of `subtle`/`ct` and dedicated analysis.
- The timing independence of `ct_eq` is a property separate from computational security. It is checked with dudect-style measurement or dedicated constant-time analysis.
- It is not a main target of CryptoVerif/EasyCrypt (there is research on side-channel extensions to EasyCrypt).
- → **State explicitly that "constant time relies on subtle"**. KMS signing is out of process in the first place (A2), so side channels on the signing key are on the Cloud KMS side.

#### (c-1) Resolved advisory: RUSTSEC-2023-0071 (Marvin Attack, `rsa` 0.9.x)

An advisory that the private-key operations of the `rsa` crate are not constant time, so the private key could be recovered from timing information.
In 2026-11 we upgraded to `rsa` 0.10 (made constant time with crypto-bigint), which resolved it, and removed the `ignore` from `deny.toml`.
What follows is the record of the **scope** and mitigations while we used 0.9. We keep it as a template for judging the same kind of advisory when one appears
(because "known but not assessed" and "known with its scope already limited" are entirely different things for an audit).

**Whether it is in scope depends on where the private key is.**

| Path | Where the RSA private-key operation happens | Advisory applies |
|---|---|---|
| With `KMS_RS256_KEY` set (**recommended**) | Cloud KMS (out of process) | **Out of scope**. Does not go through the `rsa` crate |
| Secret Manager fallback | In process (`jws::Rs256Signer`) | **In scope** |
| Auto-generated key for local development | In process (a throwaway 2048-bit key per start) | In scope, but the key is volatile and localhost only |
| **Signature verification** of RS256/RS384/RS1 (`sig.rs`, FIDO and JWS verification) | Public key only | **Out of scope** (no secret to leak) |
| ES256 (the default signing alg) | `p256` (does not go through `rsa`) | Out of scope |

**Factors that narrow the scope**:
- **There is no decryption path**. rust-idp does not support JWE and uses RSA only for signing.
  The PKCS#1 v1.5 **decryption oracle** that Marvin typically targets (the attacker sends arbitrary ciphertexts and
  measures timing) does not exist. The only remaining surface is the private-key operation during signing.
- **RS256 is a secondary path for compatibility**. The default signing alg is ES256; RS256 is kept for the OIDC Core §15.1
  mandatory-to-implement requirement and for RS256 clients (→ for fixing the alg on the input side, see the
  [Zero Trust self-assessment](./zero-trust-assessment.md)).
- What gets signed is the id_token assembled by the OP, not something whose content the attacker can freely choose.

**Operational mitigations (these are the grounds for limiting the scope)**:
1. **Set `KMS_RS256_KEY` in production**. The RSA private-key operation then leaves the process,
   and the advisory is structurally out of scope. The Secret Manager fallback is a degraded path used when
   KMS initialization fails, and `falling back to Secret Manager` appears in the startup log (= detectable).
2. Keep monitoring the advisory's status with `cargo deny check` (the audit job in CI).
3. When the upstream constant-time fix is released, upgrade the version and remove the `ignore` from `deny.toml` (done in 2026-11 with `rsa` 0.10).

**Residual risk stated explicitly**: while running degraded on the Secret Manager fallback, id_token signing for clients
that use RS256 is exposed to a timing side channel. This is a concrete case of the general point of (c)
(constant-time behavior cannot be guaranteed by types or tests, and depends on the implementation and the deployment setup), and
**the permanent fix is "removing local `rsa` private-key operations by moving fully to KMS"** (the same policy as the
tracking note in deny.toml).

#### (c-2) The trade-off between the pure-Rust policy and constant time

The pure-Rust policy, symbolized by `#![forbid(unsafe_code)]`, buys memory safety and a simple
supply chain. On the other hand, **constant time is outside the semantics of the language** (neither Rust nor C defines "the time
a computation takes" as part of the specification; the compiler may optimize into branching code as long as the result is the same),
so a pure-Rust implementation is given no means by the language to guarantee this property. This is also the structural reason
the upstream constant-time work has taken so long.

Options if stronger guarantees are required (for example, FIPS becomes a requirement, or a PQC migration starts):
- **aws-lc-rs**: has a FIPS 140-3 validated mode. Some multi-precision arithmetic uses formally proved implementations (s2n-bignum)
- **graviola**: a thin Rust layer on formally proved assembly. Side-channel resistance is a design goal
- **libcrux**: Rust generated by extraction from F* proofs (achieving both "pure Rust" and "proof")

Each of these stays within the `JwsSigner` / `sig.rs` seam, so the impact of a swap is limited.
Since there is no such requirement at present, we **do not adopt them and only set the revisit triggers above**.

## What this start achieved (this document) and realistic next steps

**What this document achieves**: it breaks A4 down from "blindly assuming, all at once, that p256/sha2/base64/subtle are correct" into
**"(a) design security = established in the literature and citable / (b) implementation correctness = relies on crate audits, deeper work with hax / (c) constant time = relies on subtle,
with the known advisory RUSTSEC-2023-0071 given an explicit scope and mitigations in (c-1)"**,
and assigns the right tool and the current assurance to each gap. This is the A4 version of "making premises explicit".

This also sets our position toward audits: having residual risk is not in itself a defect;
what is asked is **"whether the scope has been identified, mitigations designed, revisit conditions decided, and all of it recorded"**.
(c-1) accepted RUSTSEC-2023-0071 in that form, and resolved it once a fixed version came out.

**Next steps when deeper assurance is needed (in increasing weight)**:
1. **A CryptoVerif computational model** (medium scale): model rust-idp's use of signatures (id_token/DPoP/client-auth) computationally,
   upgrading L1's *symbolic* unforgeability to *computational* unforgeability. This corresponds to a computational version of Tamarin #5 (ID token).
   Note: CryptoVerif is not installed (currently only tamarin/maude/kani). Installation and model building are needed.
2. **hax extraction** (large scale): extract the security core of signing/verification from Rust to F*/ProVerif and step into implementation correctness.
3. **Constant-time analysis** (local): measure/analyze constant time at the places that use `ct_eq`.
4. **Moving RS256 fully to KMS** (small scale, high priority): drop the Secret Manager fallback and
   remove local `rsa` private-key operations. The only step that structurally removes the residual risk of (c-1).

Each is an example of "formal methods are not a silver bullet": **(a) is settled by citation, and (b)(c) remain**. A4 is run with this structure.

## Link to the premise list

With this document, **A4** in the [Zero Trust self-assessment](./zero-trust-assessment.md) is updated from "a blind assumption" to
**"design = established by citation / implementation = relies on crate audits (deeper work with hax) / constant time = subtle"**. The residual gaps (b)(c) are already listed in the GAP section.
