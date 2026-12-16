# Screens: メール

## SC-034 確かめのメール（登録のリンク）
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-034
- Kind: 画面でない面. Parent: none (root)
- Opens: SC-005 (登録の passkey を作る画面)
- Operations: A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-071 (メール / 送る)
- Source: `src/mailer.rs:46-57`
- Promises: none

## SC-035 登録済みの知らせのメール
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-035
- Kind: 画面でない面. Parent: none (root)
- Operations: A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-071 (メール / 送る)
- Source: `src/mailer.rs:60-71`
- Promises: none

## SC-036 復旧のメール
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-036
- Kind: 画面でない面. Parent: none (root)
- Opens: SC-007 (復旧の passkey を作る画面)
- Operations: A-026 (登録の申し込み（signup） / 確かめのメールを送る), A-036 (復旧の申し込み（recover） / 復旧のメールを送る), A-071 (メール / 送る)
- Source: `src/mailer.rs:74-87`
- Promises: none

## SC-037 passkey が足された知らせのメール
- Page: https://docs.amate.ai/idp/requirements/#sc-SC-037
- Kind: 画面でない面. Parent: none (root)
- Operations: A-038 (passkey / 置換), A-071 (メール / 送る)
- Source: `src/mailer.rs:90-97`
- Promises: none
