# Screens: ログインと登録（利用者のブラウザ）

## SC-001 passkey でサインインする画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-001
- Kind: 画面. Parent: none (root)
- Operations: A-005 (認可の要求（authorize） / 取得), A-007 (ログインの challenge（login/passkey/options） / 追加), A-008 (SSO のセッション（sid） / ログインして code を出す)
- Direct link: RP がブラウザを /authorize へ送り（A-003）、/login/{uid} に着く
- Source: `src/web/login.rs:18-145`
- Promises: none

## SC-002 別のブラウザで始めたサインインの案内
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-002
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- Shown when: interaction を始めた印（cookie）がこのブラウザに無いとき
- Operations: A-005 (認可の要求（authorize） / 取得)
- Source: `src/web/login.rs:39-61`
- Promises: none

## SC-003 メールで登録する画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-003
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- Operations: A-026 (登録の申し込み（signup） / 確かめのメールを送る)
- Source: `src/web/register.rs:24-55`
- Promises: none

## SC-004 passkey を作り直す申し込みの画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-004
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- Operations: A-036 (復旧の申し込み（recover） / 復旧のメールを送る)
- Source: `src/web/recover.rs:95-124`
- Promises: none

## SC-005 登録の passkey を作る画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-005
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- How to open: リンクで直接開く
- Operations: A-027 (登録の申し込み（signup） / 取得), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加)
- Direct link: 確かめのメールのリンク（/signup/verify、アプリからは /r を経る）
- Source: `src/web/register.rs:233-375`
- Promises: none

## SC-006 招待の passkey を作る画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-006
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- How to open: リンクで直接開く
- Operations: A-040 (招待（invite） / 取得), A-028 (登録の challenge（signup/passkey/options） / 追加), A-029 (アカウント / 追加)
- Direct link: RP が招待（A-039）で受け取ったリンクを利用者に渡す
- Source: `src/web/register.rs:670-729`
- Promises: none

## SC-007 復旧の passkey を作る画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-007
- Kind: 画面. Parent: SC-001 (passkey でサインインする画面)
- How to open: リンクで直接開く
- Operations: A-037 (復旧の challenge（recover/options） / 追加), A-038 (passkey / 追加), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加)
- Direct link: 復旧のメールのリンク（/recover?t=…）
- Source: `src/web/recover.rs:125-235`
- Promises: none

## SC-008 メールで登録する
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-008
- Kind: メニュー. Parent: SC-001 (passkey でサインインする画面)
- Opens: SC-003 (メールで登録する画面)
- Destination: 移る メールで登録する画面 (src/web/login.rs:88)
- Source: `src/web/login.rs:88`
- Promises: PRM-144 (RD-144)
- Requirement detail RD-144: When someone asks for a sign-up or recovery email from the sign-in page, then opens the link and finishes creating a passkey in the same browser that started that sign-in, the original sign-in is completed and continues. If the browser that asked for the email or the browser that opened the link is not the one that started the sign-in, it does not continue, and they are sent to the account page instead.

## SC-009 passkey が使えない
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-009
- Kind: メニュー. Parent: SC-001 (passkey でサインインする画面)
- Opens: SC-004 (passkey を作り直す申し込みの画面)
- Destination: 移る 復旧の申し込みの画面 (src/web/login.rs:89)
- Source: `src/web/login.rs:89`
- Promises: PRM-144 (RD-144)
- Requirement detail RD-144: When someone asks for a sign-up or recovery email from the sign-in page, then opens the link and finishes creating a passkey in the same browser that started that sign-in, the original sign-in is completed and continues. If the browser that asked for the email or the browser that opened the link is not the one that started the sign-in, it does not continue, and they are sent to the account page instead.

## SC-010 取り消す
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-010
- Kind: メニュー. Parent: SC-001 (passkey でサインインする画面)
- Operations: A-006 (認可の要求（authorize） / 取り消す)
- Destination: 操作 登録済みの redirect_uri へ access_denied を返す (src/web/login.rs:91)
- Promises: none
