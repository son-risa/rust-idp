# Screens: CIBA の承認

## SC-015 CIBA の要求を承認する画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-015
- Kind: 画面. Parent: none (root)
- Shown when: サインインしていなければ、サインインへの案内だけ
- Operations: A-020 (CIBA の要求（ciba） / 一覧), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-025 (CIBA の要求（ciba） / 拒否する)
- Source: `src/web/ciba.rs:450-558`
- Promises: none

## SC-042 サインイン
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-042
- Kind: メニュー. Parent: SC-015 (CIBA の要求を承認する画面)
- Opens: SC-038 (試しの RP の入口)
- Destination: 移る サインインの画面（未ログインのとき。サインインの後は ?next=ciba で承認の画面へ戻る） (src/web/ciba.rs:564)
- Source: `src/web/ciba.rs:564`
- Promises: none
