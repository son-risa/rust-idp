# Verification map (by client profile)

For each client profile, this lists which Tamarin models (and lemmas) apply to that client shape, which conformance tests exercise that shape, and which premises it relies on.
It is a table to keep from mixing up which client shape we mean when we say "formally verified" or "passed the conformance tests".

- The profile categories follow `dcr::ClientProfile` in the code (`Public`, `ConfidentialSecret`, `ConfidentialKey`) and the flags in the client record
  (`token_endpoint_auth_method`, `require_par`, `require_pkce`, `dpop_bound`, in `model::Client`).
  Combinations where the flags are set individually, and CIBA, are not in `ClientProfile`, so they get their own rows.
- Premise IDs are rows (an ID and model pair) of [`formal/premises.json`](../formal/premises.json). In each model's section,
  "Premises surfaced → how rust-idp upholds them" ([`formal/README.md`](../formal/README.md)) is the table built from the premise list.
- User authentication (passkey) applies to every profile in the same way. `webauthn.spthy` (`authentication`, `challenge_single_use`,
  premises P-AKEY, P-ORIGIN, P-CHAL, P-SIG) is not repeated in the table below.
- Refresh token rotation and family revocation apply to every profile in the same way. `refresh.spthy` (premises P-RSINGLE, P-RFAMILY) is not repeated either.

## Table

| profile | client auth / PAR / PKCE / token | Tamarin models and lemmas that apply | conformance test plan that exercised this shape | premise IDs relied on | production clients (as of 2026-11-27) |
|---|---|---|---|---|---|
| `Public` | `none` / none / always required / DPoP-bound | `oauth_code_pkce_public.spthy` (`code_single_use`, `token_secrecy`). `composition_public_pkce_dpop.spthy` (#8: `comp_resource_secrecy`, `code_single_use`). `dpop_binding.spthy` (`dpop_sender_constraining`). `id_token.spthy` (`idtoken_integrity`). Necessity: `oauth_code_public_NEG_no_pkce`, `composition_public_NEG_no_redirect`, `composition_public_NEG_no_cnf` | None | `dpop_binding.spthy`: P-DKEY, P-CNF, P-PROOFSIG, P-JTI. `id_token.spthy`: P-OPKEY, P-AUD, P-NONCE, P-SIG, P-ISS. The premises of #8 and `oauth_code_pkce_public` (exact redirect_uri match and so on) have no IDs in the premise list (only in the prose tables of the README) | 2 trial RPs (web and mobile) |
| `ConfidentialSecret` | `client_secret_basic` / none / required / Bearer | `composition_code_bearer_secret.spthy` (#11): `intercepted_code_unusable`, `token_secrecy`, `no_injection`, `consent_agreement`, `client_auth_sound`, `resource_secrecy`. Properties it cannot show: `limit_bearer_theft_usable`, `limit_secret_leak_impersonation`, `limit_logged_secret_is_reusable`, `limit_secret_leak_resource`. Necessity: `composition_bearer_NEG_no_pkce`. `id_token.spthy` (`idtoken_integrity`). **#6 `composition_code_dpop` does not apply** (it assumes DPoP) | None | `composition_code_bearer_secret.spthy`: P-VERIFIER, P-TLS, P-ENVSEP, P-ATSTORE, P-CSECRET, P-SECRETCMP, P-NOCREDLOG. `id_token.spthy`: P-OPKEY, P-AUD, P-NONCE, P-SIG, P-ISS | 1 development RP (the 2 clients of the main production RP were moved to private_key_jwt on 2026-11-27) |
| `private_key_jwt` with flags set individually (a combination not in `ClientProfile`) | `private_key_jwt` / none / required / Bearer | `composition_code_bearer_pkjwt.spthy` (#11): `intercepted_code_unusable`, `token_secrecy`, `no_injection`, `consent_agreement`, `client_auth_sound`, `resource_secrecy`. Properties it cannot show: `limit_bearer_theft_usable`, `limit_key_leak_impersonation`, `limit_key_leak_resource`. Removing jti single use breaks `client_auth_sound` (no NEG version is kept because it may exceed the CI time limit; README model #11). `id_token.spthy` (`idtoken_integrity`) | None | `composition_code_bearer_pkjwt.spthy`: P-VERIFIER, P-TLS, P-ENVSEP, P-ATSTORE, P-CPRIVKEY, P-AJTI, P-NOLEGACYSECRET. `id_token.spthy`: P-OPKEY, P-AUD, P-NONCE, P-SIG, P-ISS | **The main production RP** (2 clients; moved on 2026-11-27) |
| `private_key_jwt` + PAR with flags set individually (a combination not in `ClientProfile`) | `private_key_jwt` / required / required / Bearer | `composition_code_par_pkjwt.spthy` (#12): `par_integrity`, `request_integrity`, `request_uri_single_use`, `intercepted_code_unusable`, `consent_agreement`, `client_auth_sound`, `resource_secrecy`. Necessity: `composition_par_NEG_no_par` (`par_integrity` and `request_integrity` break). `id_token.spthy` (`idtoken_integrity`) | None | `composition_code_par_pkjwt.spthy`: P-VERIFIER, P-TLS, P-ENVSEP, P-ATSTORE, P-CPRIVKEY, P-AJTI, P-NOLEGACYSECRET, P-REQUIREPAR, P-PARSTORED, P-PARBIND, P-PARONCE, P-PARFRESH. `id_token.spthy`: P-OPKEY, P-AUD, P-NONCE, P-SIG, P-ISS | 0. Where the main production RP moves when it adopts PAR (set `require_par=true`) |
| `ConfidentialKey` (FAPI2 equivalent) | `private_key_jwt` / required / required / DPoP-bound | `oauth_code_pkce.spthy` (#1: `code_single_use`, `token_secrecy`). `dpop_binding.spthy` (#2). `composition_code_dpop.spthy` (#6: `comp_resource_secrecy`). `id_token.spthy` (#5). Necessity: `oauth_code_NEG_no_singleuse`, `composition_NEG_no_cnf`, `composition_NEG_no_clientauth`, `dpop_NEG_no_cnf`. PAR is covered by #12 in a form without DPoP (there is no model of PAR combined with DPoP) | OIDF FAPI 2.0 Security Profile test plan (suite alias `rustop-fapi2`). 0 failures caused by the implementation; the TLS items remain (as written in the old README; there is no record). The repository has no record of the plan ID, run date, suite version, or target commit | `oauth_code_pkce.spthy`: P-SINGLEUSE, P-CODEFRESH, P-VERIFIER, P-CKEY, P-REG, P-TLS. `dpop_binding.spthy`: P-DKEY, P-CNF, P-PROOFSIG, P-JTI. `id_token.spthy`: P-OPKEY, P-AUD, P-NONCE, P-SIG, P-ISS. The premises of #6 have no IDs in the premise list | 0 (the 2 clients for conformance testing are on staging only) |
| CIBA (a grant, not a `ClientProfile`) | `client_secret_basic` / — / — / Bearer | `ciba_rar.spthy` (#3: `binding_integrity`, `mandate_single_use`). Necessity: `ciba_NEG_no_binding`, `ciba_NEG_no_singleuse`. **#7 `composition_ciba_dpop_rar` does not apply** (it assumes private_key_jwt and DPoP) | None | `ciba_rar.spthy`: P-BIND, P-UREAD, P-MSINGLE, P-CAUTH, P-UAUTH | 1 CIBA RP |

The production client counts are the result of the 2026-11-25 review reading the production Firestore `clients`, plus the 2026-11-27 switch (the 2 clients of the main production RP moved to private_key_jwt). When a client is added or its flags change,
fix this column too.

## Premises we currently have no way to check

Among the premises marked `outside` (cannot be tested) in the premise list, those that affect the shape of the main production RP:

| ID | Premise | When it breaks (model lemmas) |
|---|---|---|
| P-TLS | The channel to the token endpoint and the RS is TLS with server authentication | A premise of every lemma |
| P-ENVSEP | Only the production version can use the ID token signing key (staging and production use separate keys) | The model has no leak rule for this. The 2026-11-25 review pointed out that staging was signing with the same signing key as production |
| P-CSECRET | The client's shared secret does not leak from the client's store | `limit_secret_leak_impersonation`, `limit_secret_leak_resource` |
| P-NOCREDLOG | The `Authorization` header of token requests is not left in logs | `limit_logged_secret_is_reusable` |
| P-CPRIVKEY | The client's private key does not leak from the client's store | `limit_key_leak_impersonation`, `limit_key_leak_resource` |
| P-ATSTORE | The Bearer access token does not leak on the client side | `limit_bearer_theft_usable` |

## What changes when the main production RP moves to private_key_jwt

- A client authentication value leaked from logs can no longer be used to impersonate (log leakage drops out of the conditions of `client_auth_sound`. P-NOCREDLOG is no longer needed,
  and the model puts P-AJTI (jti single use) in its place). P-NOLEGACYSECRET is upheld by `ClientSecretBasic::authenticate`. It refuses unless the registered method is `client_secret_basic`,
  so even if a secret hash remains on a moved client, it does not pass with Basic.
- If the key leaks from the store, it breaks just as `client_secret_basic` does (`limit_key_leak_*`).
- Because it stays Bearer, a stolen access token can still be used (`limit_bearer_theft_usable`). DPoP (#6) is what closes this.
- The current `ClientProfile` has no profile for `private_key_jwt` without PAR and DPoP (`ConfidentialKey` always adds PAR and DPoP).
  To move, either add a profile or set the flags in the client record individually.
