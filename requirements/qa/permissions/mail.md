# Objects × operations × permissions: メール

## A-071 メール × 送る
- Page: https://docs.amate.ai/idp/requirements/#op-A-071
- Type: 動作. Operation: 送る. Original name: mailer. Via: 親
- Status: 内部のきっかけで動く
- Permissions: no row (人や client の入口が無く、内部のきっかけで動く（権限の行を持たない）)
- Screens: SC-034 (確かめのメール（登録のリンク）), SC-035 (登録済みの知らせのメール), SC-036 (復旧のメール), SC-037 (passkey が足された知らせのメール)
- External systems: X-06 (Resend（メールの送り手）)
- Note: 登録（A-026）・復旧（A-036・A-038）の中で送る。passkey が足された知らせは、復旧（A-038）・アカウントの画面からの追加（A-034）・既にあるアカウントへの登録し直し（A-029）で送る。招待（A-039）はリンクを返すだけでメールは送らない（src/web/register.rs:527-589）
- Promises: PRM-143 (RD-143)
- Requirement detail RD-143: When someone asks for a sign-up or recovery email, an address whose account has a passkey gets a recovery link (or, if the account is disabled or belongs to an administrator and so cannot be recovered, a notice without a link), and any other address gets a sign-up link. The response on the page or to the app is the same in every case, so it does not reveal whether the address is registered. When a passkey is added (by recovery, from the account page, or by signing up again to an existing account), the owner is told by email; signing up a new account sends no such notice.
