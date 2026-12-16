# Screens: 管理画面

## SC-016 管理画面の表紙
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-016
- Kind: 画面. Parent: none (root)
- Shown when: 管理者だけ（未ログインはサインインへ、管理者でなければ 403）
- Operations: A-048 (管理画面の表紙（admin） / 取得)
- Source: `src/web/admin.rs:206-221`
- Promises: none

## SC-017 利用者の一覧
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-017
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-049 (アカウント / 一覧)
- Source: `src/web/admin.rs:225-281`
- Promises: none

## SC-018 利用者の詳しい画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-018
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Shown when: 止める: 相手が止まっておらず、自分でないとき, 戻す: 相手が止めてあるとき, 消す: 相手が止めてあり、管理者でないとき, passkey だけ消す: 相手が自分でも管理者でもないとき, 管理者にする・外す: 相手が管理者でない・管理者のとき
- Operations: A-050 (アカウント / 取得), A-041 (アカウント / 止める), A-042 (アカウント / 更新), A-043 (アカウント / 削除), A-044 (passkey / 削除), A-045 (管理者（admins） / 追加), A-046 (管理者（admins） / 削除), A-074 (SSO のセッション（sid）と token / 削除)
- Source: `src/web/admin.rs:283-468`
- Promises: none

## SC-019 client の一覧
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-019
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-052 (client / 一覧)
- Source: `src/web/admin.rs:787-819`
- Promises: none

## SC-020 client の詳しい画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-020
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-053 (client / 取得), A-054 (client / 失効させる), A-055 (client / 更新)
- Source: `src/web/admin.rs:821-928`
- Promises: none

## SC-021 IAT の一覧
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-021
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-056 (登録の鍵（Initial Access Token） / 一覧), A-058 (登録の鍵（Initial Access Token） / 失効させる)
- Source: `src/web/admin.rs:1128-1177`
- Promises: none

## SC-022 IAT を発行する画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-022
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-057 (登録の鍵（Initial Access Token） / 追加)
- Source: `src/web/admin.rs:1232-1264`
- Promises: none

## SC-023 発行した IAT を一度だけ見せる画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-023
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- How to open: リンクで直接開く
- Operations: A-059 (登録の鍵の生の値（iats/flash） / 一度だけ見せる)
- Direct link: 発行（A-057）の後に送られる。1 度見せたら消える
- Source: `src/web/admin.rs:1410-1490`
- Promises: none

## SC-024 監査の記録
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-024
- Kind: 画面. Parent: SC-016 (管理画面の表紙)
- Operations: A-051 (監査の記録（audit） / 一覧)
- Source: `src/web/admin.rs:750-783`
- Promises: none

## SC-025 表紙
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-025
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Opens: SC-016 (管理画面の表紙)
- Destination: 移る 管理画面の表紙 (src/web/admin.rs:124)
- Source: `src/web/admin.rs:124`
- Promises: none

## SC-026 利用者
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-026
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Opens: SC-017 (利用者の一覧)
- Destination: 移る 利用者の一覧 (src/web/admin.rs:125)
- Source: `src/web/admin.rs:125`
- Promises: none

## SC-027 client
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-027
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Opens: SC-019 (client の一覧)
- Destination: 移る client の一覧 (src/web/admin.rs:126)
- Source: `src/web/admin.rs:126`
- Promises: none

## SC-028 IAT
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-028
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Opens: SC-021 (IAT の一覧)
- Destination: 移る IAT の一覧 (src/web/admin.rs:127)
- Source: `src/web/admin.rs:127`
- Promises: none

## SC-029 監査
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-029
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Opens: SC-024 (監査の記録)
- Destination: 移る 監査の記録 (src/web/admin.rs:128)
- Source: `src/web/admin.rs:128`
- Promises: none

## SC-030 ログアウト
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-030
- Kind: メニュー. Parent: SC-016 (管理画面の表紙)
- Operations: A-014 (SSO のセッション（sid） / 削除)
- Destination: 操作 セッションを消す（確かめの form） (src/web/admin.rs:123)
- Source: `src/web/admin.rs:129`
- Promises: none

## SC-031 利用者の行
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-031
- Kind: メニュー. Parent: SC-017 (利用者の一覧)
- Opens: SC-018 (利用者の詳しい画面)
- Destination: 移る 利用者の詳しい画面 (src/web/admin.rs:267)
- Source: `src/web/admin.rs:267`
- Promises: none

## SC-032 client の行
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-032
- Kind: メニュー. Parent: SC-019 (client の一覧)
- Opens: SC-020 (client の詳しい画面)
- Destination: 移る client の詳しい画面 (src/web/admin.rs:806)
- Source: `src/web/admin.rs:806`
- Promises: none

## SC-033 発行する
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-033
- Kind: メニュー. Parent: SC-021 (IAT の一覧)
- Opens: SC-022 (IAT を発行する画面)
- Destination: 移る IAT を発行する画面 (src/web/admin.rs:1174)
- Source: `src/web/admin.rs:1174`
- Promises: none
