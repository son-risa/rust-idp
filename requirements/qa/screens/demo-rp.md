# Screens: 試しの RP

## SC-038 試しの RP の入口
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-038
- Kind: 画面. Parent: none (root)
- Operations: A-060 (試しの RP（デモ） / ログインを試す)
- Source: `src/web/pages.rs:10-61`
- Promises: none

## SC-039 試しの RP の profile の画面
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-039
- Kind: 画面. Parent: SC-038 (試しの RP の入口)
- How to open: リンクで直接開く
- Operations: A-060 (試しの RP（デモ） / ログインを試す), A-009 (token（access・refresh・ID） / 発行する), A-016 (利用者の claims（userinfo） / 取得), A-017 (利用者の profile（me/profile） / 取得), A-018 (利用者の profile（me/profile） / 更新), A-020 (CIBA の要求（ciba） / 一覧), A-023 (CIBA の承認の challenge（ciba/passkey-options） / 追加), A-024 (CIBA の要求（ciba） / 承認する), A-025 (CIBA の要求（ciba） / 拒否する)
- Direct link: 認可の後に /callback へ送り返される
- Source: `src/web/pages.rs:76-277`
- Promises: none

## SC-040 サインイン
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-040
- Kind: メニュー. Parent: SC-038 (試しの RP の入口)
- Operations: A-003 (認可の要求（authorize） / 追加)
- Destination: 操作 /authorize へ送る (src/web/pages.rs:29-43)
- Promises: none

## SC-041 ログアウト
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-041
- Kind: メニュー. Parent: SC-039 (試しの RP の profile の画面)
- Operations: A-014 (SSO のセッション（sid） / 削除)
- Destination: 操作 /end-session へ送る (src/web/pages.rs:146-155)
- Promises: none
