# Objects × operations × permissions: passkey

## A-034 passkey × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-034
- Type: 追加. Operation: (none). Original name: account/passkeys/verify. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-06 (Resend（メールの送り手）)
- Tables written: D-002 accountLocks (sure), D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-024 sessions (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-81 (RD-81), PRM-124 (RD-124)
- Requirement detail RD-81: Adding, deleting and renaming passkeys is allowed only for a session recently verified with a passkey.
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Entry 1: API の道 `POST /account/passkeys/verify`
  - 認証の種類: `cookie（sid、確かめ済み）、passkey`
  - 条件: A-033 と同じ。challenge をその人のために出したとき
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:442-532`

## A-035 passkey × 削除
- Page: https://docs.amate.ai/idp/requirements/#op-A-035
- Type: 削除. Operation: (none). Original name: account/passkeys/delete（1 つ）. Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-011 (アカウントの画面（passkey と名前）)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-001 accessTokens (sure), D-002 accountLocks (sure), D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-023 refreshTokens (sure), D-024 sessions (sure)
- Promises: PRM-21 (RD-21), PRM-79 (RD-79), PRM-80 (RD-80), PRM-81 (RD-81), PRM-125 (RD-125), PRM-160 (RD-160)
- Requirement detail RD-21: Deleting a passkey revokes the sessions and tokens on other devices.
- Requirement detail RD-79: The last passkey cannot be deleted (even if two are deleted at once, one remains).
- Requirement detail RD-80: Passkeys that existed before a recovery cannot be deleted for one day after the recovery.
- Requirement detail RD-81: Adding, deleting and renaming passkeys is allowed only for a session recently verified with a passkey.
- Requirement detail RD-125: When revoking an account's credentials (suspension, deletion, deleting one or all passkeys, recovery), if any kind could not be searched or any session or token found could not be removed, completion is not reported; an error is returned and the count is recorded in the audit log. Deletion keeps the account rather than removing it. Deleting a passkey revokes, then deletes, then revokes again, and returns an error if either revocation falls short (if the first one falls short, deletion from the account page does not delete the passkey).
- Requirement detail RD-160: A removed passkey does not come back, neither from fields in the old format nor by recording a use of it.
- Entry 1: API の道 `POST /account/passkeys/delete`
  - 認証の種類: `cookie（sid、確かめ済み）`
  - 条件: 最後の 1 つは消せない。復旧したばかりの passkey は消せない。消したら、ほかのセッションと token を失効させる
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/account.rs:539-624`

## A-038 passkey × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-038
- Type: 追加. Operation: (none). Original name: recover/verify（新しい passkey を足し、ほかのセッションと token を失効させる）. Via: 親
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-007 (復旧の passkey を作る画面), SC-037 (passkey が足された知らせのメール)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ), X-06 (Resend（メールの送り手）)
- Tables written: D-001 accessTokens (sure), D-002 accountLocks (sure), D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-014 emailChallenges (sure), D-018 interactions (sure), D-023 refreshTokens (sure), D-024 sessions (sure), D-025 webauthnChallenges (sure)
- Promises: PRM-22 (RD-22), PRM-124 (RD-124), PRM-125 (RD-125), PRM-148 (RD-148), PRM-169 (RD-169)
- Requirement detail RD-22: Adding a new passkey through recovery revokes the other sessions and tokens (the other passkeys remain).
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Requirement detail RD-125: When revoking an account's credentials (suspension, deletion, deleting one or all passkeys, recovery), if any kind could not be searched or any session or token found could not be removed, completion is not reported; an error is returned and the count is recorded in the audit log. Deletion keeps the account rather than removing it. Deleting a passkey revokes, then deletes, then revokes again, and returns an error if either revocation falls short (if the first one falls short, deletion from the account page does not delete the passkey).
- Requirement detail RD-148: A suspended account stays suspended when its passkey is created again, including after all of its passkeys were removed.
- Requirement detail RD-169: Registering from an invitation requires a name, and an attempt refused because of the name does not use up the invitation. A recovery link is not used up by an attempt that failed.
- Entry 1: API の道 `POST /recover/verify`
  - 認証の種類: `メールの token、passkey`
  - 条件: A-037 と同じ。新しい passkey を足し、ほかのセッションと token を失効させ（前の passkey は残す）、知らせのメールを送る
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/recover.rs:352-490, src/web/recover.rs:494-529`
  - 疑い・残り: メールの受け箱を取られると passkey を足され、ほかのセッションを切られる（管理者を除く）。受け箱が本人の確かめの要になっている

## A-044 passkey × 削除
- Page: https://docs.amate.ai/idp/requirements/#op-A-044
- Type: 削除. Operation: (none). Original name: admin/users/delete-passkeys（全部）. Via: 親
- Permissions: 匿名 断 / 利用者 (自分の物) 口無し / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 断 / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-018 (利用者の詳しい画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-001 accessTokens (sure), D-002 accountLocks (sure), D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (likely), D-023 refreshTokens (sure), D-024 sessions (sure)
- Promises: PRM-70 (RD-70), PRM-73 (RD-73), PRM-125 (RD-125), PRM-160 (RD-160)
- Requirement detail RD-70: Requests that change state in the admin console are accepted only when they come from its own origin (Origin, or Referer when Origin is absent).
- Requirement detail RD-73: An administrator cannot delete their own passkeys or another administrator's passkeys from the admin console.
- Requirement detail RD-125: When revoking an account's credentials (suspension, deletion, deleting one or all passkeys, recovery), if any kind could not be searched or any session or token found could not be removed, completion is not reported; an error is returned and the count is recorded in the audit log. Deletion keeps the account rather than removing it. Deleting a passkey revokes, then deletes, then revokes again, and returns an error if either revocation falls short (if the first one falls short, deletion from the account page does not delete the passkey).
- Requirement detail RD-160: A removed passkey does not come back, neither from fields in the old format nor by recording a use of it.
- Entry 1: 管理画面の道 `POST /admin/users/{account_id}/delete-passkeys`
  - 認証の種類: `管理者`
  - 条件: 管理者だけ。状態を変える POST は自分の origin から来たものだけ（admin_same_origin。表の外の門なので、権限の印には数えない）。自分と管理者の passkey は消せない（409）。アカウントと sub は残る
  - 関係の決まり方: admins/{account_id} に在るか（src/admin_store.rs の is_admin）
  - 確かめ方: handler と試験（src/web/admin.rs:1984）を読んだ
  - 根拠: `src/web/admin.rs:7-60（require_admin・check_admin: 未ログインはサインインへ、管理者でなければ 403）, src/web/mod.rs:425-477（管理画面の道は admin_same_origin の門の内）, src/web/admin.rs:560-600`

## A-068 passkey × 置き場を移す
- Page: https://docs.amate.ai/idp/requirements/#op-A-068
- Type: 動作. Operation: 置き場を移す. Original name: migrate-credentials. Via: 全体
- Permissions: no row (権限の列の誰にも道が無い。)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-002 accountLocks (sure), D-003 accounts (sure), D-012 credentials (sure)
- Note: 運用者が運用の道具（CLI）で打つだけ。権限の列は運用者を持たない
- Promises: none
- Entry 1: 運用の道具（CLI） `migrate-credentials`
  - 確かめ方: 運用者が打つ。passkey の記録を新しい置き場へ移す
  - 根拠: `src/gcp.rs:863`
