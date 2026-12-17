# Data model: D-025 webauthnChallenges
- Page: https://docs.amate.ai/idp/requirements/#dm-D-025

- Kind: コレクション. Columns: 6. Primary key: challenge
- Relation: ~> accounts (email). 消費した challenge の email で accounts を引く (`src/web/login.rs:257, 293`)
- Relation: ~> accounts ((accountId) to (accountId)). 登録で、在るアカウントの accountId と突き合わせる (`src/registration.rs:649`)
- Unlinked column: uid: kind で中身が変わる（ログインは interactions の uid、CIBA 承認は auth_req_id、/account は "account"、復旧は "recovery"、登録は空）
- Shape: `webauthnChallenges: [{challenge:string @pk, email:string, kind:"reg"|"auth"|"ciba-approve", uid:string, accountId:string, expiresAt:timestamp, issuedAt:timestamp}]`
- Operations that read or write it (sure): A-007 (ログインの challenge（login/passkey/options） / 追加), A-008 (SSO のセッション（sid） / ログインして code を出す), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加), A-033 (passkey を足す challenge（account/passkeys/options） / 追加), A-034 (passkey / 追加), A-037 (復旧の challenge（recover/options） / 追加), A-038 (passkey / 追加)
- Promises: none
