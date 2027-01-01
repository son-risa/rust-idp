# Requirement details (rules a test can turn red)

## RD-1
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-1
- Text: An authorization code can be exchanged for tokens only once. A second exchange is refused, and the tokens issued from that code are revoked as well.
- From rows: A-009, P-SINGLEUSE
- Promises: PRM-1

## RD-3
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-3
- Text: Invitation tokens and email verification tokens can be used only once (even concurrent requests let only one through).
- From rows: A-029, A-040, P-ISINGLE
- Promises: PRM-3

## RD-4
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-4
- Text: A one-time Initial Access Token is consumed when it creates one client and does not allow a second registration (only a reusable IAT is the exception).
- From rows: A-012
- Promises: PRM-4

## RD-5
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-5
- Text: An access token's mandate can be consumed only once (compare-and-swap).
- From rows: A-011, P-MSINGLE
- Promises: PRM-5

## RD-6
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-6
- Text: An approved CIBA request (auth_req_id) is exchanged for tokens only once.
- From rows: A-009, P-MSINGLE
- Promises: PRM-6

## RD-7
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-7
- Text: A WebAuthn challenge can be used only once (even concurrent requests let only one through).
- From rows: A-008, A-029, P-CHAL
- Promises: PRM-7

## RD-8
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-8
- Text: The jti of a DPoP proof is accepted only once (replays are refused).
- From rows: A-009, A-016, P-JTI
- Promises: PRM-8

## RD-9
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-9
- Text: The jti of a client_assertion is accepted only once.
- From rows: A-009, A-015, P-AJTI
- Promises: PRM-9

## RD-10
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-10
- Text: A login interaction can be used for /authorize/resume only once (only one even when concurrent).
- From rows: A-004
- Promises: PRM-10

## RD-11
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-11
- Text: A PAR request_uri is exchanged for a code only once (only one even when concurrent).
- From rows: A-015
- Promises: PRM-11

## RD-12
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-12
- Text: The raw value of an IAT is shown only once, to the administrator who issued it (not to other administrators, and to only one even when concurrent).
- From rows: A-057, A-059
- Promises: PRM-12

## RD-13
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-13
- Text: IATs and client_secrets are not stored as raw values, only as hashes (the raw value is returned once in the response).
- From rows: A-012, A-057, P-SECRETCMP
- Promises: PRM-13

## RD-14
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-14
- Text: An email token or invitation left over after registration can no longer create a passkey.
- From rows: A-027, A-028, A-040
- Promises: PRM-14

## RD-15
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-15
- Text: A revoked access token is not accepted afterwards at any endpoint (RFC 7009).
- From rows: A-013
- Promises: PRM-15

## RD-16
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-16
- Text: Revocation removes only tokens issued to the calling client itself. For another client's token or an unknown token it returns 200 and does nothing.
- From rows: A-013
- Promises: PRM-16

## RD-17
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-17
- Text: When a used refresh token is presented, the whole family is revoked, and no refresh token of that family is accepted afterwards (regardless of the family's length).
- From rows: A-009, P-RFAMILY
- Promises: PRM-17

## RD-18
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-18
- Text: A leaked used code alone cannot revoke a legitimate user's refresh tokens (revocation happens only after every check matches).
- From rows: A-009
- Promises: PRM-18

## RD-19
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-19
- Text: Disabling an account revokes its sessions, access tokens and refresh tokens (those of other accounts remain).
- From rows: A-041
- Promises: PRM-19

## RD-20
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-20
- Text: A disabled or deleted account cannot obtain tokens from a code, a refresh token or CIBA, and can neither log in nor approve CIBA.
- From rows: A-008, A-009, A-024
- Promises: PRM-20

## RD-21
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-21
- Text: Deleting a passkey revokes the sessions and tokens on other devices.
- From rows: A-035
- Promises: PRM-21

## RD-22
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-22
- Text: Adding a new passkey through recovery revokes the other sessions and tokens (the other passkeys remain).
- From rows: A-038
- Promises: PRM-22

## RD-23
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-23
- Text: A refresh token cannot be rotated after its absolute lifetime has passed.
- From rows: A-009
- Promises: PRM-23

## RD-24
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-24
- Text: When an administrator revokes a client, the client's registration is removed.
- From rows: A-054
- Promises: PRM-24

## RD-25
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-25
- Text: When a token was revoked but could not be deleted, revocation returns 503 instead of 200 (so the RP does not wrongly believe it is dead).
- From rows: A-013
- Promises: PRM-25

## RD-26
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-26
- Text: An authorization code is exchanged for tokens only when the S256 of the PKCE verifier matches the challenge.
- From rows: A-009, P-VERIFIER
- Promises: PRM-26

## RD-27
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-27
- Text: Only S256 is accepted as the PKCE code_challenge_method (an omitted method is treated as plain and refused). Public clients must use PKCE.
- From rows: A-003, P-VERIFIER
- Promises: PRM-27

## RD-28
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-28
- Text: An access token bound to DPoP cannot be used without a proof from the bound key (cnf.jkt check on the resource server side).
- From rows: A-016, A-017, P-CNF
- Promises: PRM-28

## RD-29
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-29
- Text: A code for which authorize or PAR named a dpop_jkt is exchanged for tokens only with a DPoP proof from the same key.
- From rows: A-009, A-015
- Promises: PRM-29

## RD-30
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-30
- Text: A refresh token bound to DPoP inherits the binding, and a stolen refresh token cannot be rebound to another key. A public client's refresh token must be bound.
- From rows: A-009
- Promises: PRM-30

## RD-31
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-31
- Text: A DPoP proof is accepted only when its signature, embedded key, typ, alg, htm, htu, iat window and ath all match.
- From rows: A-009, A-016, P-PROOFSIG
- Promises: PRM-31

## RD-32
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-32
- Text: A private_key_jwt client_assertion is accepted only when the signature by the registered key, iss = sub = client_id, aud, alg and the upper bound of exp all match.
- From rows: A-009, P-CAUTH
- Promises: PRM-32

## RD-33
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-33
- Text: client_secret_basic compares the hash of the presented secret with the registered hash. Unknown clients and wrong secrets are refused.
- From rows: A-009, P-SECRETCMP, P-REG
- Promises: PRM-33

## RD-34
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-34
- Text: The none authentication method does not let a confidential client through.
- From rows: A-009
- Promises: PRM-34

## RD-35
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-35
- Text: A code, refresh token or auth_req_id is exchanged for tokens only by the client it was issued to.
- From rows: A-009
- Promises: PRM-35

## RD-36
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-36
- Text: A CIBA approval is bound to a concrete mandate, and only the approved mandate is put in the token.
- From rows: A-024, P-BIND
- Promises: PRM-36

## RD-37
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-37
- Text: A challenge for approving a CIBA request is valid only if it was issued for that request.
- From rows: A-024, P-BIND
- Promises: PRM-37

## RD-38
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-38
- Text: A login can be completed or cancelled only in the browser that started it (the interaction marker cookie).
- From rows: A-004, A-005, A-006, A-008
- Promises: PRM-38

## RD-39
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-39
- Text: A PAR request_uri can be used at /authorize only by the client that pushed it.
- From rows: A-015
- Promises: PRM-39

## RD-40
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-40
- Text: Tokens and challenges for registration, recovery and the account page cannot be used in place of one another.
- From rows: A-027, A-033, A-037
- Promises: PRM-40

## RD-41
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-41
- Text: A passkey logs in only to its owner's account and does not accept the credential id of another account.
- From rows: A-008, A-032
- Promises: PRM-41

## RD-42
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-42
- Text: A passkey assertion is verified with the signature of the registered public key.
- From rows: A-008, P-SIG(webauthn)
- Promises: PRM-42

## RD-43
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-43
- Text: WebAuthn checks clientData's origin, type and challenge, and the rpIdHash, against its own values.
- From rows: A-008, A-029, P-ORIGIN
- Promises: PRM-43

## RD-44
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-44
- Text: An assertion whose sign count does not increase (suspected clone) is refused. Authenticators that keep the count at 0 are accepted.
- From rows: A-008
- Promises: PRM-44

## RD-45
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-45
- Text: A request object is accepted only when the signature by the registered key, iss, aud, exp, nbf, iat and jti all match (alg none is refused).
- From rows: A-015, A-019
- Promises: PRM-45

## RD-46
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-46
- Text: The redirect_uri at authorize is accepted only when it is byte-for-byte identical to a registered value (no normalisation or prefix matching). If it does not match, nothing is returned to the RP.
- From rows: A-003
- Promises: PRM-46

## RD-47
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-47
- Text: The redirect_uri at the token endpoint is accepted only when it equals the redirect_uri used when the code was issued.
- From rows: A-009
- Promises: PRM-47

## RD-48
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-48
- Text: The aud of an id_token is the client_id that requested it, and iss is its own issuer.
- From rows: A-009, P-AUD, P-ISS
- Promises: PRM-48

## RD-49
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-49
- Text: The nonce of an id_token carries the nonce of the authorization request unchanged.
- From rows: A-009, P-NONCE
- Promises: PRM-49

## RD-50
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-50
- Text: An id_token is signed only with a key of the alg registered for the client (an unregistered alg does not fall back to a default).
- From rows: A-009
- Promises: PRM-50

## RD-51
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-51
- Text: The signature of an id_token can be verified with the OP's JWKS, and the kid is the JWK thumbprint.
- From rows: A-002, P-SIG(id_token), XO-002
- Promises: PRM-51

## RD-52
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-52
- Text: end-session returns only to a post_logout_redirect_uri registered by that client. For an unregistered destination it shows a confirmation and does not return.
- From rows: A-014
- Promises: PRM-52

## RD-53
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-53
- Text: end-session removes the session without confirmation only when there is an id_token_hint whose signature, iss and aud match and that names the current user.
- From rows: A-014
- Promises: PRM-53

## RD-54
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-54
- Text: DCR registers a redirect_uri only when it is https, its host is allowed by the IAT, and it has no fragment and no userinfo.
- From rows: A-012
- Promises: PRM-54

## RD-55
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-55
- Text: DCR registers only grants allowed by the IAT, and does not create a private_key_jwt client without a key source (jwks or jwks_uri).
- From rows: A-012
- Promises: PRM-55

## RD-56
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-56
- Text: post_logout_redirect_uri and initiate_login_uri are bound by the same host rule as redirect_uri.
- From rows: A-012, A-055
- Promises: PRM-56

## RD-57
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-57
- Text: The return_to of an invitation must be under an origin registered by that client.
- From rows: A-039
- Promises: PRM-57

## RD-58
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-58
- Text: Fetching a jwks_uri uses https only, refuses internal addresses after name resolution, and does not follow redirects (SSRF).
- From rows: A-009, A-012
- Promises: PRM-58

## RD-59
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-59
- Text: The response_type at authorize is code only, and scope must contain openid.
- From rows: A-003
- Promises: PRM-59

## RD-60
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-60
- Text: A refresh cannot widen the scope (narrowing is allowed).
- From rows: A-009
- Promises: PRM-60

## RD-61
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-61
- Text: The passkey options for login do not reveal whether someone is registered (the body is not read, and allowCredentials is always empty).
- From rows: A-007
- Promises: PRM-61

## RD-62
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-62
- Text: The page for requesting recovery does not tell who is registered.
- From rows: A-036
- Promises: PRM-62

## RD-63
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-63
- Text: Introspection can be used only by the client the token was issued to or by a resource server in INTROSPECTION_CLIENT_IDS. Everyone else gets only active=false.
- From rows: A-010
- Promises: PRM-63

## RD-64
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-64
- Text: Introspection and mandate consumption are limited to confidential clients.
- From rows: A-010, A-011
- Promises: PRM-64

## RD-65
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-65
- Text: Mandate consumption, too, is limited to the client the token was issued to or a resource server in INTROSPECTION_CLIENT_IDS.
- From rows: A-011
- Promises: PRM-65

## RD-66
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-66
- Text: userinfo returns only the claims allowed by the token's scope (sub is always returned).
- From rows: A-016
- Promises: PRM-66

## RD-67
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-67
- Text: sub is not written to logs in plain text (it is pseudonymised).
- From rows: A-009, ST-029
- Promises: PRM-67

## RD-68
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-68
- Text: Firestore transport error messages do not keep URLs containing ids that point to a person.
- From rows: X-03
- Promises: PRM-68

## RD-69
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-69
- Text: The Authorization header of a token request is not written to logs.
- From rows: A-009, P-NOCREDLOG
- Promises: PRM-69

## RD-70
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-70
- Text: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- From rows: A-041, A-042, A-043, A-044, A-045, A-046, A-054, A-055, A-057, A-058
- Promises: PRM-70

## RD-71
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-71
- Text: Only administrators can open the admin console (users who are not logged in go to sign-in; non-administrators get 403).
- From rows: A-047, A-048, A-049, A-050, A-051, A-052, A-053, A-056, A-057
- Promises: PRM-71

## RD-72
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-72
- Text: The last administrator cannot be removed (even with two concurrent revocations, only one succeeds).
- From rows: A-046
- Promises: PRM-72

## RD-73
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-73
- Text: An administrator cannot delete their own passkeys or another administrator's passkeys from the admin console.
- From rows: A-044
- Promises: PRM-73

## RD-74
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-74
- Text: An administrator cannot disable their own account.
- From rows: A-041
- Promises: PRM-74

## RD-75
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-75
- Text: Only an account that is disabled and is not an administrator can be deleted.
- From rows: A-043
- Promises: PRM-75

## RD-76
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-76
- Text: Only confidential clients listed in INVITE_CLIENT_IDS can request invitations and account suspension.
- From rows: A-039, A-041, P-ICLIENT
- Promises: PRM-76

## RD-77
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-77
- Text: An IdP administrator cannot be suspended through the RP endpoint.
- From rows: A-041
- Promises: PRM-77

## RD-78
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-78
- Text: Recovery is not offered to administrators or disabled accounts.
- From rows: A-037
- Promises: PRM-78

## RD-79
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-79
- Text: The last passkey cannot be deleted (even if two are deleted at once, one remains).
- From rows: A-035
- Promises: PRM-79

## RD-80
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-80
- Text: Passkeys that existed before a recovery cannot be deleted for one day after the recovery.
- From rows: A-035
- Promises: PRM-80

## RD-81
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-81
- Text: Adding, deleting and renaming passkeys is allowed only for a session recently verified with a passkey.
- From rows: A-018, A-033, A-034, A-035
- Promises: PRM-81

## RD-82
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-82
- Text: POSTs to the account page are accepted only from its own origin.
- From rows: A-018
- Promises: PRM-82

## RD-83
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-83
- Text: A person can have at most 10 passkeys.
- From rows: A-033
- Promises: PRM-83

## RD-84
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-84
- Text: Only the user a CIBA request is addressed to can obtain its challenge or deny it.
- From rows: A-023, A-025
- Promises: PRM-84

## RD-85
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-85
- Text: Approving a CIBA request requires the passkey of the addressed user (another person's passkey does not work).
- From rows: A-024, P-UAUTH
- Promises: PRM-85

## RD-86
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-86
- Text: At the token endpoint, a client can use only the grants it is allowed (allows_grant).
- From rows: A-009, A-019
- Promises: PRM-86

## RD-87
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-87
- Text: A private_key_jwt client does not get through with client_secret_basic.
- From rows: A-009, P-NOLEGACYSECRET
- Promises: PRM-87

## RD-88
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-88
- Text: The FIDO conformance test routes exist only when FIDO_CONFORMANCE_ENABLED=1.
- From rows: A-064, A-065, A-066
- Promises: PRM-88

## RD-89
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-89
- Text: Registration with a one-time IAT is allowed only within the per-IP rate limit.
- From rows: A-012
- Promises: PRM-89

## RD-90
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-90
- Text: Signup and recovery emails are sent only within the per-IP and per-address rate limits.
- From rows: A-026, A-036
- Promises: PRM-90

## RD-91
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-91
- Text: The sender cannot choose the IP used as the rate limit key.
- From rows: A-026, A-036, ST-036
- Promises: PRM-91

## RD-92
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-92
- Text: Documented routes are served with the documented method and gate. Every route in the source is documented.
- From rows: A-001
- Promises: PRM-92

## RD-93
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-93
- Text: The session cookie is SameSite=Lax, HttpOnly and Secure.
- From rows: A-008, A-032
- Promises: PRM-93

## RD-94
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-94
- Text: HTML responses carry HSTS and forbid framing.
- From rows: A-001
- Promises: PRM-94

## RD-95
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-95
- Text: Whether to use the session or ask again follows the rules for prompt=none, max_age and prompt=login.
- From rows: A-003
- Promises: PRM-95

## RD-96
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-96
- Text: DocumentStore::create_if_absent succeeds only once for the same id (only one even when concurrent).
- From rows: X-03, P-SINGLEUSE, P-ISINGLE
- Promises: PRM-96

## RD-97
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-97
- Text: DocumentStore::set_doc_if_unchanged writes only when the version read is the current version (with an old version it loses and returns false).
- From rows: A-055
- Promises: PRM-97

## RD-98
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-98
- Text: DocumentStore::delete_doc_if_unchanged deletes only when the version read is the current version.
- From rows: A-012, A-058
- Promises: PRM-98

## RD-99
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-99
- Text: DocumentStore::take_doc returns the content only once and deletes it (a second call and a concurrent loser get None).
- From rows: X-03, P-CHAL, P-ISINGLE
- Promises: PRM-99

## RD-100
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-100
- Text: A partial write to the DocumentStore keeps the other fields, and update fails when the document does not exist (it does not create it).
- From rows: X-03
- Promises: PRM-100

## RD-101
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-101
- Text: DocumentStore::query_eq returns only documents whose value matches; list_recent_ordered returns newest first up to the limit, ordering equal times by name.
- From rows: X-03
- Promises: PRM-101

## RD-102
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-102
- Text: Every DocumentStore implementation (memory, Firestore, and the Postgres one to be added) passes the same contract tests.
- From rows: X-03
- Promises: PRM-102

## RD-103
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-103
- Text: The Store (memory) does not let expired access tokens, interactions or codes be read.
- From rows: A-010, A-016
- Promises: PRM-103

## RD-104
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-104
- Text: The Store (Firestore) does not let expired access tokens be read.
- From rows: A-010, A-016
- Promises: PRM-104

## RD-105
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-105
- Text: A pushed PAR request and a nonce cannot be used after they expire (an expired nonce key can be accepted again).
- From rows: A-015
- Promises: PRM-105

## RD-106
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-106
- Text: Each kind of record has its own retention period, and the sweep removes only expired records.
- From rows: A-069
- Promises: PRM-106

## RD-107
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-107
- Text: Uniqueness: a credential id belongs to exactly one account, and a client_id or IAT hash that collides is not registered.
- From rows: A-012, A-029
- Promises: PRM-107

## RD-108
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-108
- Text: When the store cannot answer, it fails closed (rotation, interactions and nonce consumption do not go through; the response is a 5xx).
- From rows: A-004, A-009, X-03
- Promises: PRM-108

## RD-109
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-109
- Text: A request refused by the store is returned as an error, not as a lost race (false). A request that gets no answer times out.
- From rows: X-03
- Promises: PRM-109

## RD-110
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-110
- Text: Revoking a family leaves no refresh token of the family, even with a partial deletion failure, a cycle, or a rotation between reading and deleting.
- From rows: A-009, P-RFAMILY
- Promises: PRM-110

## RD-111
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-111
- Text: When a rotation loses the compare-and-swap, no new refresh token is left, and when it races with family revocation, revocation wins.
- From rows: A-009, P-RSINGLE, P-RFAMILY
- Promises: PRM-111

## RD-112
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-112
- Text: The tests and guard points named by the list of formal verification premises (formal/premises.json) exist in the code.
- From rows: (none)
- Promises: PRM-112

## RD-113
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-113
- Text: Values placed in a response reach the RP unchanged even when they contain delimiter characters or non-ASCII characters. No value under another name is created.
- From rows: A-003
- Promises: PRM-113

## RD-114
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-114
- Text: The query that a redirect_uri already has is kept when delivering.
- From rows: A-003
- Promises: PRM-114

## RD-115
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-115
- Text: The destination is only the redirect_uri that was passed. The port, the path and a trailing `/` are not changed either.
- From rows: A-003
- Promises: PRM-115

## RD-116
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-116
- Text: The validation returns the same answer for the same request, however many times and in whatever order it is run.
- From rows: A-003
- Promises: PRM-116

## RD-117
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-117
- Text: When the validation refuses, it uses only errors that can be returned to the RP in an authorization response (not invalid_client and the like).
- From rows: A-003
- Promises: PRM-117

## RD-118
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-118
- Text: The rate limits (signup and recovery emails: 30 per hour per IP and 5 per hour per address; DCR: 5 per hour per IP; CIBA requests: 3 per 60 seconds per client and login_hint) are a single limit across all instances that share the same store. Concurrent requests do not get past the limit.
- From rows: A-012, A-019, A-026, A-036
- Promises: PRM-118

## RD-120
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-120
- Text: A token removed by revocation, a session removed by logout, and the sessions and tokens of a disabled account stop being accepted immediately on other instances too.
- From rows: A-013, A-014, A-041
- Promises: PRM-120

## RD-122
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-122
- Text: Even when instances are replaced (an instance stops in the middle of a login and a new one starts), the in-progress login state, sessions, authorization codes and access tokens remain in the store, and the new instance can continue.
- From rows: A-003, A-004, A-007, A-008, A-009, A-016
- Promises: PRM-122

## RD-123
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-123
- Text: One rust-idp claims only one issuer. It does not accept a request object or client_assertion whose aud is not its own issuer, nor an id_token_hint whose iss is not its own issuer.
- From rows: A-009, A-014, A-015, P-ISS, P-AUD
- Promises: PRM-123

## RD-124
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-124
- Text: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- From rows: A-003, A-008, A-014, A-024, A-029, A-030, A-031, A-032, A-034, A-038, A-040, A-062
- Promises: PRM-124

## RD-125
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-125
- Text: When revoking an account's credentials (suspension, deletion, deleting one or all passkeys, recovery), if any kind could not be searched or any session or token found could not be removed, completion is not reported; an error is returned and the count is recorded in the audit log. Deletion keeps the account rather than removing it. Deleting a passkey revokes, then deletes, then revokes again, and returns an error if either revocation falls short (if the first one falls short, deletion from the account page does not delete the passkey).
- From rows: A-035, A-038, A-041, A-043, A-044
- Promises: PRM-125

## RD-126
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-126
- Text: When the store does not answer, the rate-limited endpoints (signup and recovery emails, DCR, CIBA requests), one-time exchanges (authorization codes, refresh tokens, CIBA), use of in-progress login state (interactions) and the access token endpoints all refuse instead of letting the request through.
- From rows: A-004, A-009, A-010, A-012, A-019, A-026, A-036
- Promises: PRM-126

## RD-127
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-127
- Text: The ciba:approve scope can be requested only by a client whose registered scope lists ciba:approve. Another client that asks for it at /authorize (including through PAR) or in a CIBA request is refused with invalid_scope, and a refresh cannot add ciba:approve when the original grant lacked it (the refused refresh does not use up the refresh token). Clients registered through DCR do not get it.
- From rows: A-003, A-009, A-015, A-019
- Promises: PRM-127

## RD-128
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-128
- Text: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- From rows: A-020, A-021, A-022, A-023, A-025, A-073
- Promises: PRM-128

## RD-129
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-129
- Text: The list of pending requests (the /ciba page and /ciba/pending) and the history of answered requests (/ciba/history) return only requests addressed to the user who identified themselves.
- From rows: A-020, A-021
- Promises: PRM-129

## RD-130
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-130
- Text: The data of the push that tells a device about a CIBA request carries only its type and the auth_req_id. It does not carry the scope, binding_message or authorization_details; the app fetches them again from /ciba/pending.
- From rows: A-019, A-070
- Promises: PRM-130

## RD-131
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-131
- Text: A device's push token belongs to the user who registered it last, and approval notices reach a device only for that user. When another user registers the same token, notices for the previous user no longer go to that device, including through a registration left in the old form. A user keeps at most 10 devices, newest first. Deleting an account removes all of that user's device registrations and leaves other users' devices alone.
- From rows: A-022, A-043, A-070
- Promises: PRM-131

## RD-132
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-132
- Text: Deleting a notification target (DELETE /ciba/fcm-tokens) removes a token only when the calling user owns it. For another user's token or an unknown token it still answers 204 and removes nothing, so it does not reveal whether the token is registered. If the device store cannot be read or written, it answers 500 rather than saying the token is gone.
- From rows: A-073
- Promises: PRM-132

## RD-133
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-133
- Text: /par removes the client credentials (client_assertion, client_assertion_type, client_secret) from the pushed request before storing it, and keeps the other values unchanged.
- From rows: A-015
- Promises: PRM-133

## RD-134
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-134
- Text: For a client registered to require pushed authorization requests, /authorize refuses a request that does not come through a request_uri with invalid_request and issues no code. A request that comes through a request_uri proceeds with the pushed values only; values placed on the front channel, such as scope or code_challenge, do not override them.
- From rows: A-003, A-015, P-REQUIREPAR, P-PARSTORED
- Promises: PRM-134

## RD-135
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-135
- Text: In the app association file (apple-app-site-association), only the app that the registration page hands over to is listed in applinks, which open the email links (/r). Apps that only use passkeys are listed in webcredentials only. Each app appears once, and if no app is configured the file answers 404.
- From rows: A-063
- Promises: PRM-135

## RD-136
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-136
- Text: A refresh token can be rotated only once (the used mark is set exactly once by compare-and-swap). Even concurrent requests let at most one through; when they arrive together, both may be refused.
- From rows: A-009, P-RSINGLE
- Promises: PRM-136

## RD-137
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-137
- Text: Authorization codes, approved CIBA requests and DPoP proof jtis go through only once, even when they arrive concurrently at two instances that share the same store. A refresh token that arrives concurrently at two such instances goes through at most once (when both arrive together, both may be refused).
- From rows: A-009, P-SINGLEUSE, P-RSINGLE, P-MSINGLE, P-JTI
- Promises: PRM-137

## RD-138
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-138
- Text: A request to an old host listed in LEGACY_HOSTS is redirected with 308 to the same path and query on ORIGIN, so a POST keeps its body. The app association file (apple-app-site-association) is the only exception.
- From rows: ST-028, ST-031
- Promises: PRM-138

## RD-139
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-139
- Text: In a deployment with BASE_PATH set, opening / at the root of the host or {BASE_PATH}/ redirects to the {BASE_PATH} entry page.
- From rows: A-061
- Promises: PRM-139

## RD-140
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-140
- Text: In production, if either the ES256 or the RS256 signing key can be read from neither KMS nor Secret Manager (including when the value cannot be loaded as a key), the server stops at startup instead of running with a key generated on the spot.
- From rows: ST-025, ST-026, ST-027, X-01, X-02, XO-003
- Promises: PRM-140

## RD-141
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-141
- Text: When someone who is not signed in opens the admin console, they are sent to the sign-in page at the entry. Once they sign in there, they are returned to the admin console; if the sign-in ends in an error, they are not returned.
- From rows: A-048, A-060
- Promises: PRM-141

## RD-142
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-142
- Text: Every operation in the admin console or the CLI that changes state (disabling, re-enabling or deleting an account, removing passkeys, granting or revoking administrator rights, revoking a client or an IAT, and so on), and every passkey a user adds or removes, leaves one record in the audit log of who did what to which item. If the record cannot be written, the operation is refused.
- From rows: A-072, XO-064
- Promises: PRM-142

## RD-143
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-143
- Text: When someone asks for a sign-up or recovery email, an address whose account has a passkey gets a recovery link (or, if the account is disabled or belongs to an administrator and so cannot be recovered, a notice without a link), and any other address gets a sign-up link. The response on the page or to the app is the same in every case, so it does not reveal whether the address is registered. When a passkey is added (by recovery, from the account page, or by signing up again to an existing account), the owner is told by email; signing up a new account sends no such notice.
- From rows: A-071
- Promises: PRM-143

## RD-144
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-144
- Text: When someone asks for a sign-up or recovery email from the sign-in page, then opens the link and finishes creating a passkey in the same browser that started that sign-in, the original sign-in is completed and continues. If the browser that asked for the email or the browser that opened the link is not the one that started the sign-in, it does not continue, and they are sent to the account page instead.
- From rows: SC-008, SC-009
- Promises: PRM-144

## RD-145
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-145
- Text: The "Back to the app" button on the account page appears only as a link to the entry (initiate_login_uri) registered by the named client, with iss added. It does not appear for an unknown client or for a client without an entry.
- From rows: SC-013
- Promises: PRM-145

## RD-146
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-146
- Text: In a binary built without the gcp feature, if SQLITE_PATH is set but the file cannot be opened, or the binary was built without the sqlite feature, the server stops at startup instead of running with its storage in memory.
- From rows: ST-038
- Promises: PRM-146

## RD-147
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-147
- Text: Signing out of all devices removes every session (including the one on the device used), access token and refresh token of that person, and does not disable the account. Other people's sessions and tokens are left as they are. The person can do it from the account page and an admin from the user page; both leave an audit record. If any of them cannot be looked up or removed, success is not reported. On the account page the session on the device used is removed last and its cookie is kept on failure, so pressing again retries. The time of the sign-out is recorded on the account before anything is removed, and no token is issued from a code or refresh token that comes from a sign-in at or before that time, or from a CIBA request created at or before that time, including a refresh token rotated while the removal was running. A session from a sign-in at or before that time is treated as signed out by /authorize, the account page, the admin console and the CIBA approval page (only pressing sign-out-everywhere again still works with it). A pending CIBA request created at or before that time is closed as denied when the person's pending requests are listed or when the same client asks again for the same person: it is not listed, the client's poll gets access_denied, and asking again makes a new request.
- From rows: A-074
- Promises: PRM-147

## RD-148
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-148
- Text: A suspended account stays suspended when its passkey is created again, including after all of its passkeys were removed.
- From rows: A-029, A-038, A-041
- Promises: PRM-148

## RD-149
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-149
- Text: A CIBA auth_req_id is made from 256 random bits, so it cannot be guessed.
- From rows: A-019
- Promises: PRM-149

## RD-150
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-150
- Text: Approving or rejecting a CIBA request takes effect only while the request is pending. Even when they race, only the first one takes effect, and the answer cannot be changed afterwards.
- From rows: A-024, A-025
- Promises: PRM-150

## RD-151
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-151
- Text: A client_id that is not registered is refused even with the none client authentication method (with invalid_client at both authorize and the token endpoint).
- From rows: A-003, A-009
- Promises: PRM-151

## RD-152
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-152
- Text: With a private_key_jwt assertion, only a client registered for private_key_jwt gets through.
- From rows: A-009
- Promises: PRM-152

## RD-153
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-153
- Text: A client registered through DCR as a private_key_jwt client (ConfidentialKey) is required to use PKCE, PAR and DPoP, and no client_secret is issued to it.
- From rows: A-012
- Promises: PRM-153

## RD-154
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-154
- Text: Verifying a passkey requires the user presence (UP) flag, and also the user verification (UV) flag when user verification was required.
- From rows: A-008, A-029
- Promises: PRM-154

## RD-155
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-155
- Text: If signing a token fails, no token is issued (the access token is not stored either), and the error does not reveal where the key is (the KMS name).
- From rows: A-009
- Promises: PRM-155

## RD-156
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-156
- Text: A refresh token that has no family (and so would escape revoking the family) is not rotated; the user has to sign in again.
- From rows: A-009
- Promises: PRM-156

## RD-157
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-157
- Text: A rejected CIBA request and a CIBA request still waiting for approval are not exchanged for tokens (access_denied and authorization_pending are returned).
- From rows: A-009
- Promises: PRM-157

## RD-158
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-158
- Text: Tokens issued from a refresh token do not carry over the acr of the earlier sign-in.
- From rows: A-009
- Promises: PRM-158

## RD-159
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-159
- Text: Rate limit records do not hold email addresses or IP addresses as they are.
- From rows: A-012, A-019, A-026, A-036
- Promises: PRM-159

## RD-160
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-160
- Text: A removed passkey does not come back, neither from fields in the old format nor by recording a use of it.
- From rows: A-008, A-035, A-044
- Promises: PRM-160

## RD-161
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-161
- Text: A name with control characters, characters that change the writing direction, or too many characters is refused, and when it is refused no field is written (the same for registration, invitations, the account page and the profile API).
- From rows: A-018, A-029
- Promises: PRM-161

## RD-162
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-162
- Text: When a sign-in has expired, the page sends the user back, with iss added, only to the login entry (initiate_login_uri) registered by the client named in the request. It does not send the user back for a client without an entry or for an unknown client.
- From rows: A-003, A-005
- Promises: PRM-162

## RD-163
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-163
- Text: Values written by users (such as names) are shown on pages in a form that cannot act as HTML or script.
- From rows: A-030, A-040
- Promises: PRM-163

## RD-164
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-164
- Text: Every response carries nosniff, and HTML responses carry a Permissions-Policy that limits passkeys to our own origin.
- From rows: A-001
- Promises: PRM-164

## RD-165
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-165
- Text: When an email link (registration, recovery or invitation) for another account is opened in a browser that is signed in, the user is asked before switching accounts.
- From rows: A-027, A-036, A-040
- Promises: PRM-165

## RD-166
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-166
- Text: Deleting an account removes all of its passkeys.
- From rows: A-043
- Promises: PRM-166

## RD-167
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-167
- Text: The sub in the ID token and userinfo is the account id, not the email address, and it does not change when the passkey is created again.
- From rows: A-009, A-016
- Promises: PRM-167

## RD-168
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-168
- Text: The confirmation POST for logout is accepted only when it comes from our own origin.
- From rows: A-014
- Promises: PRM-168

## RD-169
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-169
- Text: Registering from an invitation requires a name, and an attempt refused because of the name does not use up the invitation. A recovery link is not used up by an attempt that failed.
- From rows: A-029, A-038, A-040
- Promises: PRM-169

## RD-170
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-170
- Text: If the address to invite is already registered, no invitation link is issued.
- From rows: A-039
- Promises: PRM-170

## RD-171
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-171
- Text: A token obtained at the token endpoint with a DPoP proof is bound to that proof's key (cnf.jkt holds the key's thumbprint).
- From rows: A-009
- Promises: PRM-171

## RD-172
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-172
- Text: Finishing creating a passkey after verifying an email address leaves the user signed in as that person.
- From rows: A-029
- Promises: PRM-172

## RD-173
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-173
- Text: A CIBA approval challenge records when it was issued. A challenge issued at or before the time of signing out of all devices cannot approve the request, even with a valid passkey signature; a challenge with no issue time is treated the same way. A challenge issued after that time can approve.
- From rows: A-023, A-024, A-074
- Promises: PRM-173

## RD-174
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-174
- Text: When the CIBA approval page has no session, when asking for the approval challenge returns 401, or when the approval returns 401 with the body sign-in required, it shows a message asking to sign in again with a link that carries the mark ?next=ciba. After signing in, the user is returned to the approval page. Only the marks admin and ciba are accepted, and no URL is carried.
- From rows: A-020, A-023, A-024, A-060
- Promises: PRM-174

## RD-175
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-175
- Text: At startup in production, each key version listed in KMS_ES256_VERIFY_ONLY or KMS_RS256_VERIFY_ONLY (comma-separated cryptoKeyVersion paths; surrounding spaces and empty items are ignored) is published in /jwks and used to verify ID Tokens, but never to sign. Versions in the RS256 variable are read as RS256 keys and versions in the ES256 variable as ES256 keys. A version that cannot be read is logged as kms_verify_only_key_skipped and skipped; the other versions are still published and startup continues.
- From rows: ST-039, ST-040, X-01
- Promises: PRM-175

## RD-176
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-176
- Text: The client detail page of the admin console shows a button that removes the client's secret only when the client has a secret and its token_endpoint_auth_method is neither client_secret_basic nor empty (the RFC 7591 default). Pressing it stores the client without a client_secret and leaves one audit record (clear_client_secret). A removal request for a client that signs in with client_secret_basic or the empty default is refused with 400, and the secret is kept.
- From rows: A-055
- Promises: PRM-176

## RD-177
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-177
- Text: The client detail page of the admin console has a button that switches the client's require_par. Only true or false is accepted (any other value is refused with 400); a change is stored and leaves one audit record (set_require_par).
- From rows: A-055
- Promises: PRM-177

## RD-178
- Page: https://docs.amate.ai/idp/requirements/#rd-RD-178
- Text: The client detail page of the admin console has a button that switches the client's dpop_bound. Only true or false is accepted (any other value is refused with 400); a change is stored and leaves one audit record (set_dpop_bound). Only the button that turns it on first asks for confirmation, saying that a client that does not send DPoP proofs can no longer sign in.
- From rows: A-055
- Promises: PRM-178
