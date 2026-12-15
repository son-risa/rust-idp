# 画面: 試しの RP

## SC-038 試しの RP の入口
- 種類: 画面。親: 無し（根）
- できる操作: A-060（試しの RP（デモ） / ログインを試す）
- 根拠: `src/web/pages.rs:10-61`
- 約束: なし

## SC-039 試しの RP の profile の画面
- 種類: 画面。親: SC-038（試しの RP の入口）
- 開き方: リンクで直接開く
- できる操作: A-060（試しの RP（デモ） / ログインを試す）、A-009（token（access・refresh・ID） / 発行する）、A-016（利用者の claims（userinfo） / 取得）、A-017（利用者の profile（me/profile） / 取得）、A-018（利用者の profile（me/profile） / 更新）、A-020（CIBA の要求（ciba） / 一覧）、A-023（CIBA の承認の challenge（ciba/passkey-options） / 追加）、A-024（CIBA の要求（ciba） / 承認する）、A-025（CIBA の要求（ciba） / 拒否する）
- 直に開く: 認可の後に /callback へ送り返される
- 根拠: `src/web/pages.rs:76-277`
- 約束: なし

## SC-040 サインイン
- 種類: メニュー。親: SC-038（試しの RP の入口）
- できる操作: A-003（認可の要求（authorize） / 追加）
- 行き先: 操作 /authorize へ送る（src/web/pages.rs:29-43）
- 約束: なし

## SC-041 ログアウト
- 種類: メニュー。親: SC-039（試しの RP の profile の画面）
- できる操作: A-014（SSO のセッション（sid） / 削除）
- 行き先: 操作 /end-session へ送る（src/web/pages.rs:146-155）
- 約束: なし
