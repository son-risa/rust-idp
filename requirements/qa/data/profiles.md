# Data model: D-021 profiles
- Page: https://docs.amate.ai/idp/requirements/#dm-D-021

- Kind: コレクション. Columns: 7. Primary key: accountId
- Relation: ~> accounts ((docId) to (accountId)). アカウントを消すとき accounts の accountId で消し、/account で名前を読むときもその accountId で引く (`src/account_admin.rs:209; src/web/account.rs:194`)
- Unlinked column: email: 名は email だが中身は accountId（引数をそのまま書き、呼び手は accountId を渡す）。読む所が無い
- Shape: `profiles: [{accountId:string @pk, email:string, name:string?, nickname:string?, birthdate:string?, gender:string?, zoneinfo:string?, locale:string?}]`
- Operations that read or write it (sure): A-008 (SSO のセッション（sid） / ログインして code を出す), A-016 (利用者の claims（userinfo） / 取得), A-017 (利用者の profile（me/profile） / 取得), A-018 (利用者の profile（me/profile） / 更新), A-029 (アカウント / 追加), A-030 (アカウント（account） / 取得), A-043 (アカウント / 削除)
- Promises: none
