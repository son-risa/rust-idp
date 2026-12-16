# Objects × operations × permissions: 端末への通知（FCM）

## A-070 端末への通知（FCM） × 送る
- Page: https://docs.amate.ai/idp/requirements/#op-A-070
- Type: 動作. Operation: 送る. Original name: push. Via: 親
- Status: 内部のきっかけで動く
- Permissions: no row (人や client の入口が無く、内部のきっかけで動く（権限の行を持たない）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-05 (Firebase Cloud Messaging（FCM）)
- Tables written: D-015 fcmTokens (sure), D-027 fcmDevices (sure)
- Note: CIBA の要求（A-019）の中で、宛先の利用者の端末へ送る
- Promises: PRM-130 (RD-130), PRM-131 (RD-131)
- Requirement detail RD-130: The data of the push that tells a device about a CIBA request carries only its type and the auth_req_id. It does not carry the scope, binding_message or authorization_details; the app fetches them again from /ciba/pending.
- Requirement detail RD-131: A device's push token belongs to the user who registered it last, and approval notices reach a device only for that user. When another user registers the same token, notices for the previous user no longer go to that device, including through a registration left in the old form. A user keeps at most 10 devices, newest first. Deleting an account removes all of that user's device registrations and leaves other users' devices alone.
