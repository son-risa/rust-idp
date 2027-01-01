# Route list

The register of the HTTP routes (pairs of method and path) that rust-idp accepts. The test in `src/web/routes_tests.rs` compares this table
with the routes that `router()` in `src/web/mod.rs` actually has, and turns `cargo test` red if they disagree.
When you add or remove a route, change a method, or move a route into or out of the admin gate, fix this table in the same PR.

## How to read the table

- **Place**: `base` is under BASE_PATH (`/roidc` or similar in production). The path is relative to BASE_PATH, and `/` is BASE_PATH itself.
  `top` is directly under the host. `fido` is also directly under the host, but is mounted only when `FIDO_CONFORMANCE_ENABLED=1` (never in production).
- **method**: axum also adds HEAD to GET routes. The table does not list it.
- **path**: written as axum writes it. `{uid}` and the like capture part of the path. `{BASE_PATH}` is replaced by the value of BASE_PATH.
- **Caller**: RP (an OAuth client), RS (the side that receives access tokens), browser (the user's screen), app (an app on the user's device),
  admin (a browser on the admin screens), test tool.
- **Authentication**: what the route itself checks. "None" means anyone can call it.
  - client authentication: authentication of the client, such as `client_secret_basic` (`authenticate_client`).
  - access token: a Bearer or DPoP access token (`authenticate_token`). A token bound to DPoP needs a proof.
  - cookie (sid): the `__Host-sid` SSO session. "Verified" means only a session in which the user was recently verified with a passkey.
  - cookie (marker): the `__Host-ix_{uid}` set by `/authorize` (a marker of the browser that started the login).
  - email token: a one-time token carried in an email link.
  - invite token: the token carried in an invite link that an RP had issued through `/invites`.
  - Initial Access Token: a Bearer token, issued by an admin on the admin screens (`/admin/iats/new`), usable once to register a client (`/oauth/register`).
  - admin: in addition to cookie (sid), the account must exist in `admins/{account_id}` (`require_admin`).
- **Changes state**: "Yes" if it creates, changes or deletes stored values, or sends email. A route that only stores a WebAuthn challenge is also "Yes".
  A route that looks read-only but also cleans up expired entries and writes (`sweep_expired` in `/ciba/pending` and `/ciba/history`) is "Yes".
- **Gate**: "Yes" if `admin_same_origin` (which lets through only requests from our own origin, except GET and HEAD) applies.

## List

| Place | method | path | Caller | Authentication | Changes state | Gate |
|---|---|---|---|---|---|---|
| base | GET | `/.well-known/openid-configuration` | RP | None | No | No |
| base | GET | `/jwks` | RP, RS | None | No | No |
| base | GET | `/authorize` | Browser (from an RP) | None (cookie (sid), if present, is used for SSO) | Yes | No |
| base | GET | `/authorize/resume` | Browser | cookie (marker) | Yes | No |
| base | GET | `/login/{uid}` | Browser | cookie (marker) | No | No |
| base | GET | `/login/{uid}/cancel` | Browser | cookie (marker) | No | No |
| base | POST | `/login/{uid}/passkey/options` | Browser | None | Yes | No |
| base | POST | `/login/{uid}/passkey/verify` | Browser | passkey, cookie (marker) | Yes | No |
| base | POST | `/token` | RP | client authentication, DPoP (required if the client is dpop_bound) | Yes | No |
| base | POST | `/introspect` | RS | client authentication (a token issued to the caller, or a client in INTROSPECTION_CLIENT_IDS) | No | No |
| base | POST | `/oauth/mandate/consume` | RS | client authentication (a token issued to the caller, or a client in INTROSPECTION_CLIENT_IDS) | Yes | No |
| base | POST | `/oauth/register` | RP | Initial Access Token (Bearer, one-time) | Yes | No |
| base | POST | `/revoke` | RP | client authentication | Yes | No |
| base | GET | `/end-session` | Browser (from an RP) | id_token_hint (if absent or it fails the check, only the confirmation screen is shown) | Yes | No |
| base | POST | `/end-session` | Browser (from an RP, or from the confirmation screen) | id_token_hint, or the confirmation screen's form (own origin only) | Yes | No |
| base | POST | `/par` | RP | client authentication, DPoP (optional) | Yes | No |
| base | GET | `/userinfo` | RP | access token | No | No |
| base | POST | `/userinfo` | RP | access token (access_token in the body is also accepted) | No | No |
| base | GET | `/me/profile` | RP | access token | No | No |
| base | PUT | `/me/profile` | RP | access token | Yes | No |
| base | POST | `/backchannel-authentication` | RP | client authentication | Yes | No |
| base | GET | `/ciba` | Browser | cookie (sid) | No | No |
| base | GET | `/ciba/pending` | App | access token (one with the `ciba:approve` scope) | Yes | No |
| base | GET | `/ciba/history` | App | access token (one with the `ciba:approve` scope) | Yes | No |
| base | POST | `/ciba/fcm-tokens` | App | access token (one with the `ciba:approve` scope) | Yes | No |
| base | DELETE | `/ciba/fcm-tokens` | App | access token (one with the `ciba:approve` scope) | Yes | No |
| base | POST | `/ciba/{auth_req_id}/passkey-options` | Browser, app | cookie (sid, from own origin) or access token. Only the user the request is addressed to | Yes | No |
| base | POST | `/ciba/{auth_req_id}/approve` | Browser, app | passkey | Yes | No |
| base | POST | `/ciba/{auth_req_id}/reject` | Browser, app | cookie (sid, from own origin) or access token. Only the user the request is addressed to | Yes | No |
| base | GET | `/signup` | Browser | None | No | No |
| base | POST | `/signup` | Browser | None | Yes | No |
| base | GET | `/signup/verify` | Browser | email token | No | No |
| base | POST | `/signup/email-challenge` | App | None | Yes | No |
| base | POST | `/signup/verify-email` | App | email token | No | No |
| base | POST | `/signup/passkey/options` | Browser, app | email token | Yes | No |
| base | POST | `/signup/passkey/verify` | Browser, app | email token, passkey | Yes | No |
| base | GET | `/account` | Browser | cookie (sid) | No | No |
| base | POST | `/account/signin/options` | Browser | None (cookie (sid), if present, narrows the passkeys) | Yes | No |
| base | POST | `/account/signin/verify` | Browser | passkey | Yes | No |
| base | POST | `/account/passkeys/options` | Browser | cookie (sid, verified) | Yes | No |
| base | POST | `/account/passkeys/verify` | Browser | cookie (sid, verified), passkey | Yes | No |
| base | POST | `/account/passkeys/delete` | Browser | cookie (sid, verified) | Yes | No |
| base | POST | `/account/profile` | Browser | cookie (sid, verified) | Yes | Yes |
| base | POST | `/account/sign-out-everywhere` | Browser | cookie (sid) | Yes | Yes |
| base | GET | `/recover` | Browser | None (email token if `t` is present) | No | No |
| base | POST | `/recover` | Browser | None | Yes | No |
| base | POST | `/recover/options` | Browser | email token | Yes | No |
| base | POST | `/recover/verify` | Browser | email token, passkey | Yes | No |
| base | POST | `/invites` | RP | client authentication (a client in INVITE_CLIENT_IDS) | Yes | No |
| base | POST | `/accounts/disable` | RP | client authentication (a client in INVITE_CLIENT_IDS) | Yes | No |
| base | GET | `/invite` | Browser | invite token | No | No |
| base | GET | `/` | Browser | None | No | No |
| base | GET | `/callback` | Browser | None | No | No |
| base | GET | `/admin/whoami` | Admin | admin | No | Yes |
| base | GET | `/admin` | Admin | admin | No | Yes |
| base | GET | `/admin/users` | Admin | admin | No | Yes |
| base | GET | `/admin/users/{account_id}` | Admin | admin | No | Yes |
| base | POST | `/admin/users/{account_id}/disable` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/enable` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/delete` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/sign-out-everywhere` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/delete-passkeys` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/grant-admin` | Admin | admin | Yes | Yes |
| base | POST | `/admin/users/{account_id}/revoke-admin` | Admin | admin | Yes | Yes |
| base | GET | `/admin/audit` | Admin | admin | No | Yes |
| base | GET | `/admin/clients` | Admin | admin | No | Yes |
| base | GET | `/admin/clients/{client_id}` | Admin | admin | No | Yes |
| base | POST | `/admin/clients/{client_id}/revoke` | Admin | admin | Yes | Yes |
| base | POST | `/admin/clients/{client_id}/post-logout` | Admin | admin | Yes | Yes |
| base | POST | `/admin/clients/{client_id}/initiate-login` | Admin | admin | Yes | Yes |
| base | POST | `/admin/clients/{client_id}/clear-secret` | Admin | admin | Yes | Yes |
| base | POST | `/admin/clients/{client_id}/require-par` | Admin | admin | Yes | Yes |
| base | POST | `/admin/clients/{client_id}/dpop-bound` | Admin | admin | Yes | Yes |
| base | GET | `/admin/iats` | Admin | admin | No | Yes |
| base | GET | `/admin/iats/new` | Admin | admin | No | Yes |
| base | POST | `/admin/iats/new` | Admin | admin | Yes | Yes |
| base | POST | `/admin/iats/{hash}/revoke` | Admin | admin | Yes | Yes |
| base | GET | `/admin/iats/flash/{flash_id}` | Admin | admin | Yes | Yes |
| top | GET | `/` | Browser | None | No | No |
| top | GET | `{BASE_PATH}/` | Browser | None | No | No |
| top | GET | `/r` | Browser (an email link) | None (the token is only passed on to the next screen) | No | No |
| top | GET | `/.well-known/apple-app-site-association` | iOS | None | No | No |
| fido | POST | `/fido/attestation/options` | Test tool | None | Yes | No |
| fido | POST | `/fido/attestation/result` | Test tool | None | Yes | No |
| fido | POST | `/fido/assertion/options` | Test tool | None | Yes | No |
| fido | POST | `/fido/assertion/result` | Test tool | None | Yes | No |
| fido | POST | `/fido/mds/_verify` | Test tool | None | No | No |
| fido | POST | `/fido/mds/config` | Test tool | None | Yes | No |

## Notes

- The `top` routes `/` and `{BASE_PATH}/` exist only when BASE_PATH is not empty, and both only redirect to BASE_PATH.
  When BASE_PATH is empty, the `base` route `/` (the RP demo) sits directly under the host.
- `/admin/iats/flash/{flash_id}` is a GET, but it deletes the value once shown. The gate lets GET through, so this route is not protected by the gate.
  It is protected by the admin check and by knowing the `flash_id`. Because it carries the raw IAT, the response has `Cache-Control: no-store`.
- `/end-session` is the Logout Endpoint of OpenID Connect RP-Initiated Logout 1.0, and accepts GET and POST.
  If the id_token_hint passes our key's signature, iss and aud (a registered client, matching client_id if given),
  and its sub is the user of the current session, the session is deleted without confirmation (exp is not checked). Otherwise, if there is a session,
  the confirmation screen is shown before deleting it. The screen's form POSTs to the same path with `confirm`, and only that POST is
  limited to our own origin, on the same idea as `admin_same_origin` (`from_own_origin`). POSTs from RPs come from other origins, so the gate is not applied.
  A request whose hint fails the check is not sent back to post_logout_redirect_uri.
  A request whose post_logout_redirect_uri does not match the client's registration also drops the return target and, if there is a session, shows the confirmation screen (it does not end in an error and leave the session in place).
  Logout from our own screens (`/account` and the admin screens) is a form POST with `confirm`, so no confirmation screen is shown.
- `/ciba/{auth_req_id}/passkey-options` and `/reject` cannot be called just by knowing the `auth_req_id` (the `auth_req_id` is in the path and ends up in logs).
  The caller identifies itself with an access token if `Authorization` is present (the same as `/ciba/pending`), otherwise with cookie (sid); if it is not the user the request is addressed to, the answer is 404.
- `/ciba/pending`, `/ciba/history`, `/ciba/fcm-tokens`, and the access-token path of the two routes above accept only tokens with the `ciba:approve` scope.
  This scope can be requested in `/authorize`, PAR or CIBA requests only by a client whose registration `scope` (RFC 7591) lists `ciba:approve`
  (other clients that request it get `invalid_scope`). It cannot be set through DCR; an admin writes it into the registration.
  The current registration is also checked on receipt, so tokens of a client removed from the registration get 403 even before they expire.
  Tokens without the scope, and tokens of clients not allowed it, get 403 even for the same user. Even if an RP holds a user's token, it cannot list or reject other RPs' requests, nor touch credential IDs or the registration of notification targets.
  When identifying by cookie, only requests from our own origin are accepted, using the same `from_own_origin` as the admin gate (otherwise 403).
  With no identification (neither `Authorization` nor sid) the answer is 401. If `auth_req_id` has a form that cannot be a Firestore document ID
  (129 characters or more, starting with `__`, and so on), it is not looked up and the answer is 404.
  For an expired request, `/passkey-options` returns 404 (the same as not existing) and `/reject` returns 409 (`expired`; it is not settled as a rejection).
  `/approve` still needs no login, as before; the passkey assertion verifies the user.
- For the `fido` routes, the CORS layer answers OPTIONS (preflight). The table's method column does not list it.
- A request that matches nothing gets 404 from `log_unmatched`.
- If the request's Host is one of `LEGACY_HOSTS` (comma-separated host names; case and port are ignored), it is sent with 308 to the same path and query on
  ORIGIN before routes are looked at. Paths not in the table are sent too. However, `/.well-known/apple-app-site-association` is returned without redirecting
  (Apple does not read a redirected AASA). If `LEGACY_HOSTS` is empty, every Host follows this table.
