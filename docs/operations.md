# Operations notes

Notes for deploying and running rust-idp. Moved here from the README when the README was made a short entry point.

## Settings (environment variables)

| Variable | Purpose |
|---|---|
| `ORIGIN` | Scheme + host (e.g. `https://<issuer-host>`) |
| `BASE_PATH` | Path prefix (e.g. `/oidc`). issuer = ORIGIN + BASE_PATH |
| `GCLOUD_PROJECT` / `GOOGLE_CLOUD_PROJECT` | Project for Firestore / KMS. Required when using Firestore with gcp (when `K_SERVICE` or `FIRESTORE_EMULATOR_HOST` is set) and for the admin subcommands; if neither is set, both startup and the CLI stop |
| `FIRESTORE_DATABASE_ID` | Firestore database name. `(default)` if unset or empty. staging is `staging`. When restoring with PITR, point this at the name of the copy |
| `PORT` / `ADDR` | Listening port (PORT on Cloud Run, ADDR locally) |
| `KMS_ES256_KEY` / `KMS_RS256_KEY` | Cloud KMS signing keys (falls back to Secret Manager if unset). A key path (`.../cryptoKeys/<name>`) signs with version 1; a path down to the version (`.../cryptoKeyVersions/<N>`) signs with that version |
| `KMS_ES256_VERIFY_ONLY` / `KMS_RS256_VERIFY_ONLY` | Versions not used for signing, only published in `/jwks` and used to check `id_token_hint` (comma-separated paths down to the version). Used before and after a key rotation. A version that cannot be read is logged (`kms_verify_only_key_skipped`) and skipped. If unset, nothing is published |
| `FIDO_RP_ID` / `FIDO_ORIGIN` / `FIDO_RP_NAME` | FIDO/WebAuthn RP settings |
| `FIDO_CONFORMANCE_ENABLED` | Enables the `/fido` conformance surface |
| `CIBA_RP_SECRET` | Secret of the CIBA client |
| `RESEND_API_KEY` | Sending email (Secret Manager) |
| `MAIL_FROM` | Sender of the email sent through Resend (e.g. `rust-idp <noreply@example.com>`). If unset, Resend is not used and email goes to the log |
| `APP_NAME` / `APP_SCHEME` / `APP_ANDROID_PACKAGE` / `APPLE_APP_ID` | The native app that passkey registration is handed to from the email link (display name, custom scheme, Android package, `<Team ID>.<Bundle ID>`). Only when all 4 are set does this app appear in the registration screen's prompt to open the app, and in the applinks (`/r`) and webcredentials of the AASA (`/.well-known/apple-app-site-association`) |
| `PASSKEY_APPLE_APP_IDS` | Apps added only to the AASA's `webcredentials` (comma-separated `<Team ID>.<Bundle ID>`). The passkey RP ID is the IdP's host, so every iOS app that uses passkeys with this IdP must be listed either in `APPLE_APP_ID` or here. Not used for the registration screen's prompt or for applinks. Even without the 4 above, one entry here is enough to serve the AASA. Startup fails if the format is wrong |
| `FAPI1_X/Y/KID` / `FAPI2_X/Y/KID` | Public keys of the FAPI2 conformance static clients `fapi-1`/`fapi-2` (**registered only when set = ON/OFF switch**. Set only in staging, never in production) |
| `CONFORMANCE_FAPI_CALLBACK` | Override of the FAPI conformance redirect |
| `EDGE_PROXY_SECRET` | Secret shared with the Cloudflare Worker placed in front (`edge/`) (Secret Manager). Only when the request's `x-edge-secret` matches it is `x-edge-client-ip` used as the sender's IP. If unset, `x-edge-*` is ignored. For staging, `EDGE_PROXY_SECRET_STAGING` in Secret Manager |
| `LOG_PSEUDONYM_KEY` | Key for pseudonymizing sub in logs |
| `INVITE_CLIENT_IDS` | client_ids that may call `/invites` and `/accounts/disable` (comma-separated) |
| `INTROSPECTION_CLIENT_IDS` | client_ids of RSs that may look up, through `/introspect` and `/oauth/mandate/consume`, access tokens issued to other clients too (comma-separated). A client not listed here can look up only tokens issued to itself |

`K_SERVICE` is set automatically by Cloud Run (the trigger that enables production features).

## People who can no longer use their passkey

- **The user (not an admin)**: from "Can't use your passkey?" (`/recover`) on the login screen or `/account`, they add one passkey on that device through an email link. Existing passkeys remain, all sessions and tokens are revoked, and the user gets a notification email. The link is valid for 15 minutes and once only. Ask them to delete the lost device's passkey in `/account` right after adding the new one.
- **Admins and suspended users**: cannot add one by email. Another admin presses "Delete passkeys only" on the admin screens, and the user registers again at `/signup` (the sub does not change).
- **When rolling back**: if you go back to a version before multiple passkeys (before #95), accounts with 0 passkeys need "Delete passkeys only" on the admin screens before they register again.

## Load testing

To put load on staging, run the Actions workflow "Load test (staging)" by hand (`.github/workflows/load-test.yml`). The target is fixed to staging; it never hits production. The pass/fail thresholds live only in `scripts/load/login-start.js`.

- Load goes only up to just before login (discovery, jwks, PAR, the 303 of authorize, and the error response of token with DPoP). Passkey login cannot be driven by a machine, so token issuance and userinfo after login are not loaded.
- In a cold start run, it sends nothing for `idle_minutes`, then measures the first single request. If staging gets other requests during the wait, the instance does not stop and it cannot be measured.
- Endpoints with rate limits (registration, CIBA, DCR) are not loaded. A 429 is counted separately from errors.
- One run is several thousand requests and uses staging's Firestore writes (PAR, interaction, DPoP jti). Do not run it many times in a row.

## Traffic after changing env

The deploy script (`scripts/lib_cloud_run.sh`) sets traffic by revision name. So if you change only env, for example with `gcloud run services update --update-env-vars`, a new revision is created but its traffic stays at 0% and its state becomes `Retired`. `status.latestReadyRevisionName` also keeps the old name. Read the new revision's name from `status.latestCreatedRevisionName` and move traffic to it.

```sh
gcloud run services update <service> --region asia-northeast1 --update-env-vars ...
R=$(gcloud run services describe <service> --region asia-northeast1 --format='value(status.latestCreatedRevisionName)')
gcloud run services update-traffic <service> --region asia-northeast1 --to-revisions "$R=100"
```

The deploy script does not pass env, so env changed this way stays across the next deploy.

## Rotating the signing keys

Switch the Cloud KMS signing keys (ES256, RS256) to a new version. So that ID Tokens signed with the previous version can still be checked, the previous version stays in `/jwks` for 15 days. ES256 and RS256 follow the same steps and may be done at the same time. Each step's env change counts as one step only once traffic has been moved, as in the previous section.

### Before you start

- **The images in both staging and production must be #162 or later.** Images before #162 cannot read a version path in `KMS_*_KEY` (they append `/cryptoKeyVersions/1` after the key path, call KMS, and fail). When KMS initialization fails, it logs an ERROR (`KMS ES256 init failed (...); falling back to Secret Manager`) and keeps signing with the Secret Manager key, and the kid changes (if Secret Manager has no key either, it does not start). Promote swaps the production and staging images, so right after a release to production, staging runs production's previous image. Look at each revision's image with `gcloud run revisions describe` and check the commit that built that image. Do not rely on the revision's `commit-sha` label: with an `--image` deploy it is carried over from the previous revision.
- Go through staging first, then do production. staging and production use separate key rings (`oidc-staging`, `oidc`). If the key were shared, just creating a version in staging would add a version to the production key too.

### Steps

Below, `<key>` is `projects/<project>/locations/<region>/keyRings/<keyring>/cryptoKeys/<es256|rs256>`; version 1 is the current version and version 2 is the new one.

1. Create a new version in KMS and wait for it to become `ENABLED` (right after creation it is `PENDING_GENERATION`). This step does not deploy. While env points at the key path, signing stays on version 1.
   ```sh
   gcloud kms keys versions create --key es256 --keyring <keyring> --location <region>
   ```
2. Add `KMS_ES256_VERIFY_ONLY=<key>/cryptoKeyVersions/2` and move traffic. Signing stays on version 1, and version 2 appears in `/jwks` ahead of time.
   - Check: the startup log shows `KMS_ES256_VERIFY_ONLY: publishing kid "<kid>" for verification only`, and that kid appears at the end of `/jwks`. Note this kid.
   - Wait until the RPs' cached jwks expire. `/jwks` does not return `Cache-Control`, so how long it is cached differs by RP. Find the longest cache time among the connected RPs and wait that long.
3. Set `KMS_ES256_KEY=<key>/cryptoKeyVersions/2` and `KMS_ES256_VERIFY_ONLY=<key>/cryptoKeyVersions/1`, and move traffic. Version 2 signs, and version 1 remains only for checking.
   - Check: the kid at the top of `/jwks` (signing keys come first) is the kid noted in step 2. The startup log does not show `KMS ES256 init failed` or `kms_verify_only_key_skipped`. `ES256 signing via Cloud KMS` does not show the version, so it alone does not prove signing with version 2.
   - Note the time traffic was moved. It is the starting point for step 4.
4. 15 days after the time in step 3, remove `KMS_ES256_VERIFY_ONLY` (`--remove-env-vars`) and move traffic, check that only version 2's kid remains in `/jwks`, and then disable version 1 in KMS (`gcloud kms keys versions disable 1 ...`). In the reverse order, version 1, still published, cannot be read and `kms_verify_only_key_skipped` appears.
   - 15 days is the refresh token lifetime of 14 days plus 1 day of margin. During the 14 days of a refresh token, an RP may hold ID Tokens signed with the previous key. Logout's `id_token_hint` is accepted even when expired, so the previous key is needed while RPs hold them.

### Going back to an earlier image in the middle of a rotation

If you go back to an image before #162 while `KMS_*_KEY` points at a version path (`scripts/rollback.sh`, or promote putting the previous image on staging), it falls back to the Secret Manager key as described in "Before you start". Before going back to the earlier image, set `KMS_*_KEY` back to the key path (version 1) and remove `KMS_*_VERIFY_ONLY`. ID Tokens signed with version 2 can no longer be checked from that point on.

## Restoring Firestore with PITR

Firestore's `(default)` (production) and `staging` have PITR (7 days) and delete protection enabled. PITR does not restore by overwriting the current database; it **copies the contents at the given time into a database with a different name**. To restore, create the copy, then point Cloud Run's `FIRESTORE_DATABASE_ID` at that name (`Firestore::new` in `src/firestore.rs` reads this env).

1. Decide the time to restore to (you cannot go back more than 7 days). Give it on a minute boundary.
2. Copy into a database with a different name.
   ```sh
   gcloud firestore databases clone \
     --source-database=projects/<project>/databases/<source-name> \
     --snapshot-time=<UTC time, e.g. 2026-11-26T10:20:00Z> \
     --destination-database=<copy-name>
   ```
   In a practice run on staging, the copy took 9 and a half minutes. The time depends on the amount of data.
3. Change Cloud Run's `FIRESTORE_DATABASE_ID` to the copy's name and move traffic (as in "Traffic after changing env").

**The switch in step 3 has not been practiced yet.** The runtime service account's permissions on the copy, the copy's index and TTL settings, and what to do with writes to the original database between the copy time and the switch (they are lost) will be added after checking them in practice.

## Allowing a restricted scope to a client

`ciba:approve` (the scope of tokens that enter the CIBA approval endpoints) can be requested only by clients whose registration `scope` lists it. DCR does not add it. For an existing registration, write it as follows (other fields are not changed; `--scope ""` removes it).

```sh
rust-idp set-client-scope --client <approval app client_id> --scope ciba:approve
rust-idp set-client-scope --client demo-rp --scope ciba:approve
```

- Before shipping the version that limits the approval endpoints by scope, write it for the approval app's client and `demo-rp` in both the staging and production Firestore. If you ship without writing it, the approval app's tokens get 403 at the approval endpoints. The demo screen looks at the registration and does not request `ciba:approve`, so sign-in and the admin screens do not stop.
- If an earlier version without scope saves a client again on the admin screens, `scope` is lost (the earlier version drops fields it does not know and writes the rest back). While shipping, and after going back to an earlier version, do not save clients on the admin screens. After going back, write it again.
- After shipping, users of the approval app sign in again (the previous refresh token cannot widen the scope).
- A demo screen left open from the version before shipping requests the previous scope. Reopen it after shipping.

## Former name

Former name rust-op. Moved from `david3080/rust-op` to `son-risa/rust-idp` on 2026-09-26. The crate name and binary name were changed to `rust-idp` on 2026-11-23. The Cloud Run service names were changed to `rust-idp` and `rust-idp-staging` in 2026-11. The deploy service account (`rust-op-deployer`) and the runtime service account (`rust-op-runtime`) keep the former name.
