# Data model: D-004 accountsByUuid
- Page: https://docs.amate.ai/idp/requirements/#dm-D-004

- Kind: コレクション. Columns: 1. Primary key: accountId
- Relation: ~> accounts (email). accountId から email を引き、その email で accounts を引く (`src/registration.rs:1068-1077; src/web/login.rs:283, 293`)
- Relation: ~> accounts ((docId) to (accountId)). accounts の accountId で消す (`src/account_admin.rs:210`)
- Shape: `accountsByUuid: [{accountId:string @pk, email:string}]`
- Operations that read or write it (sure): A-008 (SSO のセッション（sid） / ログインして code を出す), A-016 (利用者の claims（userinfo） / 取得), A-018 (利用者の profile（me/profile） / 更新), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-027 (登録の申し込み（signup） / 取得), A-029 (アカウント / 追加), A-030 (アカウント（account） / 取得), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加), A-033 (passkey を足す challenge（account/passkeys/options） / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-038 (passkey / 置換), A-040 (招待（invite） / 取得), A-041 (アカウント / 止める), A-042 (アカウント / 更新), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-050 (アカウント / 取得), A-074 (SSO のセッション（sid）と token / 削除)
- Promises: none
