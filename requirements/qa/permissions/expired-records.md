# Objects × operations × permissions: 期限の切れた記録

## A-069 期限の切れた記録 × 掃除する
- Page: https://docs.amate.ai/idp/requirements/#op-A-069
- Type: 動作. Operation: 掃除する. Original name: sweep_expired. Via: 全体
- Status: 内部のきっかけで動く
- Permissions: no row (人や client の入口が無く、内部のきっかけで動く（権限の行を持たない）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-010 cibaRequests (sure), D-009 cibaHistory (sure)
- Note: 時間（定期の掃除）と、/ciba/pending・/ciba/history の中で動く
- Promises: PRM-106 (RD-106)
- Requirement detail RD-106: Each kind of record has its own retention period, and the sweep removes only expired records.
