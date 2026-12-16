# Screens: アカウントの画面

## SC-011 アカウントの画面（passkey と名前）
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-011
- Kind: 画面. Parent: none (root)
- Shown when: セッションが無いか止まったアカウントなら、サインインのボタンだけ, 名前を保存・passkey を足す・消すは、最近 passkey で確かめたセッションのとき
- Operations: A-030 (アカウント（account） / 取得), A-031 (サインインの challenge（account/signin/options） / 追加), A-032 (SSO のセッション（sid） / 追加), A-033 (passkey を足す challenge（account/passkeys/options） / 追加), A-034 (passkey / 追加), A-035 (passkey / 削除), A-018 (利用者の profile（me/profile） / 更新), A-074 (SSO のセッション（sid）と token / 削除)
- Source: `src/web/account.rs:127-326`
- Promises: none

## SC-012 passkey が使えない
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-012
- Kind: メニュー. Parent: SC-011 (アカウントの画面（passkey と名前）)
- Opens: SC-004 (passkey を作り直す申し込みの画面)
- Destination: 移る 復旧の申し込みの画面 (src/web/account.rs:146)
- Source: `src/web/account.rs:146`
- Promises: none

## SC-013 アプリに戻る
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-013
- Kind: メニュー. Parent: SC-011 (アカウントの画面（passkey と名前）)
- Destination: 画面の中だけ client の入口（initiate_login_uri）へ移るだけで、本体に要求を出さない (src/web/account.rs:198-205)
- Source: `src/web/account.rs:202`
- Promises: PRM-145 (RD-145)
- Requirement detail RD-145: The "Back to the app" button on the account page appears only as a link to the entry (initiate_login_uri) registered by the named client, with iss added. It does not appear for an unknown client or for a client without an entry.

## SC-014 サインアウト
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-014
- Kind: メニュー. Parent: SC-011 (アカウントの画面（passkey と名前）)
- Operations: A-014 (SSO のセッション（sid） / 削除)
- Destination: 操作 セッションを消す（確かめの form） (src/web/account.rs:217)
- Promises: none
