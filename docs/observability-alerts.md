# Detection foundation: alertable events and threshold alerts (ZT Behavioral monitoring / Foundation)

The substance of the **Foundation tier** of area 4 (Behavioral monitoring) in the [Zero Trust self-assessment](./zero-trust-assessment.md).
The framework's Foundation is to "**define expected behavior by hand**" and set "**threshold-based alerts on deviations**".

Because rust-idp runs on Cloud Run + Cloud Logging (the service name was changed from `rust-op` to `rust-idp` in 2026-11; until the old service is deleted, the actual metrics and alerts watch both names), the responsibilities split in two:
- **App (code, implemented)**: emits alertable security events consistently as structured logs.
- **Monitoring (Cloud Monitoring, config)**: sets log-based metrics + threshold alert policies on those events.

**The app-side signals are already in place** (table below). This document defines what those signals mean, their expected baselines, and how to set the alerts.
**Threshold, window and notification target values are not published** (this document only says which alert watches what).
No in-app alerts are built (holding thresholds on the Cloud Monitoring side is the Foundation shape).

> Enterprise/Advanced (automatic first-pass triage, statistical anomaly detection, SOAR) is out of scope. This document goes up to Foundation (signals + thresholds).

## Alertable events (already emitted by the app)

tracing-json structure: the event name is `jsonPayload.fields.event`, accompanying fields are also `jsonPayload.fields.*`,
and the one from the span (request_id) is `jsonPayload.span.request_id`. severity follows the tracing level (WARN→`WARNING` / ERROR→`ERROR`).

| event | severity | What it signals | Expected baseline |
|---|---|---|---|
| `client_auth_failed` | WARN | Client authentication failure at the token endpoint = **credential attack / key mismatch** | Nearly 0 (confidential clients hold the correct key) |
| `login_failed` | WARN | Passkey authentication failure = **brute force / illegitimate attempts** | A small ratio of login_success |
| `kms_sign_failed` | ERROR | Signing failure with the signing key = **loss of integrity/availability** (A2) | **0** |
| `http_request` (status≥500) | INFO | Internal server error = **availability** | Nearly 0 |
| `dcr_client_registered` | INFO | Dynamic client registration = **abuse of registration** (if an IAT leaks) | Rare (IAT gate / manual) |
| `token_issued` | INFO | Token issuance volume = **abnormal issuance spike** | Normal baseline volume |

Auxiliary signals: `latency_ms` of `http_request` (dwell/performance), the volume of `login_success`/`token_issued` (normal baseline).
**PII**: `fields.sub` in `token_issued`/`login_success` is **pseudonymized** (a stable correlation token `h:...`; `web::pseudonymize_sub`;
plaintext email is not left in logs). Correlation per subject is possible with the pseudonymized token. Reverse lookup is done with the
salt when `LOG_PSEUDONYM_KEY` is set plus matching against candidates (when unset it is a plain SHA256, so resistance to guessing is weak).

## Expected baselines (hand definition of "normal" = Foundation)

- For `kms_sign_failed` and 5xx, **0 is normal**.
- `client_auth_failed` is **nearly 0** (confidential clients hold the correct private_key_jwt key). Continued occurrence = key mismatch or attack.
- `login_failed` is a **small ratio** of `login_success`. A rising ratio = a sign of a credential attack.
- `dcr_client_registered` is **rare** (IAT gate). Repeated occurrence = suspected IAT leak.
- `token_issued` is at **normal volume**. A sudden jump by orders of magnitude = abnormal.

## How to set them up in Cloud Monitoring (snippets to run; applying is gated)

Choosing the notification target (email/Slack etc.) is an operational decision, so **policies are created only on explicit instruction** (gated, like deploys).
The following assumes project `fido2-8b943` and service `api`.

### 1) log-based counter metric (counting events)

```sh
# Example: a counter metric that counts client_auth_failed
gcloud logging metrics create rust_op_client_auth_failed \
  --project=fido2-8b943 \
  --description="token endpoint client auth failures (credential attack signal)" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="client_auth_failed"'

# kms_sign_failed (0 when normal; the count that triggers a notification lives only in the monitoring settings)
gcloud logging metrics create rust_op_kms_sign_failed \
  --project=fido2-8b943 \
  --description="KMS signing failures (integrity/availability)" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="kms_sign_failed"'

# 5xx (http_request with status>=500)
gcloud logging metrics create rust_op_http_5xx \
  --project=fido2-8b943 \
  --description="server-side 5xx rate" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="http_request" jsonPayload.fields.status>=500'
```

`login_failed` / `dcr_client_registered` are created the same way with `jsonPayload.fields.event="..."`.

### 2) Threshold alert policies (notification target = user's choice required)

On each metric, set a policy that notifies when the count within a window exceeds a threshold. Thresholds, windows and notification targets are decided in operations and are not written in this document.
The shape (`<...>` takes a non-public value):

```sh
gcloud alpha monitoring policies create \
  --project=fido2-8b943 \
  --display-name="rust-idp: KMS sign failed" \
  --condition-display-name="kms_sign_failed" \
  --condition-filter='metric.type="logging.googleapis.com/user/rust_op_kms_sign_failed" resource.type="cloud_run_revision"' \
  --condition-threshold-value=<THRESHOLD> \
  --condition-threshold-comparison=COMPARISON_GT \
  --condition-threshold-duration=<DURATION> \
  --aggregation='{"alignmentPeriod":"<WINDOW>","perSeriesAligner":"ALIGN_SUM"}' \
  --notification-channels=<CHANNEL>
```

`client_auth_failed`, `login_failed` and `http_5xx` are created in the same shape.

## What is done and what remains (honestly)

- **done (code, running in production)**: structured emission of alertable security events. request_id correlation ([Step3](./zero-trust-assessment.md)).
- **done (this document, config definitions)**: expected baselines, definitions of the log-based metrics/alert policies, and snippets to run them (threshold values are not published).
- **done (applied to Cloud Monitoring and deduplicated 2026-06-09, project fido2-8b943)**: merged into the existing "OP:" alerting base (built 2026-06-02). They were first created as `rust_op_*`/`rust-op:`, but duplicated the existing `op_*`/`OP:`, so they were **deleted**, and only the 2 missing ones were added under the "OP:" naming. **The snippets above are generic examples; the actual metric/policy names are `op_`/`OP:`**.
  - 7 alert policies (all `OP:`. Thresholds, windows and notification targets are not published. Checked against the list on 2026-12-07):
    - `OP: auth failure spike` — count of `client_auth_failed` and `login_failed` (existing. Combined authentication failures)
    - `OP: 5xx error spike` — count of 5xx (existing)
    - `OP: signing key unavailable (fail-closed startup abort)` (existing. Fail-closed signing key at startup)
    - `OP: KMS sign failed (runtime)` — count of `kms_sign_failed` (**added**. Signing failure at runtime)
    - `OP: DCR registration spike` — count of `dcr_client_registered` (**added**)
    - `OP: token issuance spike` — count of `token_issued` (**added** 2026-12-07. Of the NF-17 events, this was the only one without an alert)
    - `OP: refresh token reuse (theft / family revoked)` (existing. Outside the NF-17 events)
  - log-based metrics (`op_`): `op_client_auth_failed` / `op_login_failed` / `op_token_issued` (existing) + `op_kms_sign_failed` / `op_dcr_registered` (added)
  - Notification channel: email (verified). The address is not published.
- **done (end-to-end demonstration 2026-06-09)**: confirmed in a test: credential stuffing (repeated authentication failures at `/token`) → aggregated in `op_client_auth_failed` → `OP: auth failure spike` fires → **email delivered**. Once the failure events left the window, it resolved automatically.
- **remaining (Enterprise/Advanced, out of scope)**: automatic first-pass triage, statistical anomaly detection, agentic SOAR, immutable audit logs.
