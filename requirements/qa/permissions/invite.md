# Objects × operations × permissions: 招待（invite）

## A-040 招待（invite） × 取得
- Page: https://docs.amate.ai/idp/requirements/#op-A-040
- Type: 取得. Operation: (none). Original name: 招待のリンクを開く. Via: 直接
- Permissions: 匿名 条件つき / 利用者 (自分の物) 条件つき / 利用者 (自分のでない物) 条件つき / 管理者 (自分の物) 条件つき / 管理者 (自分のでない物) 条件つき / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- Screens: SC-006 (招待の passkey を作る画面)
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-003 accounts (sure), D-004 accountsByUuid (sure), D-012 credentials (sure), D-014 emailChallenges (sure), D-024 sessions (sure)
- Promises: PRM-3 (RD-3), PRM-14 (RD-14), PRM-124 (RD-124), PRM-163 (RD-163), PRM-165 (RD-165), PRM-169 (RD-169)
- Requirement detail RD-3: Invitation tokens and email verification tokens can be used only once (even concurrent requests let only one through).
- Requirement detail RD-14: An email token or invitation left over after registration can no longer create a passkey.
- Requirement detail RD-124: When the store does not answer while reading, writing or deleting a session, the error is not discarded and success is not reported. If the session cannot be read, the user is treated as not logged in and the request does not proceed but returns 500 (/authorize returns server_error and state to the RP); the logout confirmation and the check for being logged in with another account are not skipped. If it cannot be written, no sid cookie is issued. If logout cannot delete it, the user is not sent back to the RP; the cookie is kept, and a 500 with a form to try again is returned.
- Requirement detail RD-163: Values written by users (such as names) are shown on pages in a form that cannot act as HTML or script.
- Requirement detail RD-165: When an email link (registration, recovery or invitation) for another account is opened in a browser that is signed in, the user is asked before switching accounts.
- Requirement detail RD-169: Registering from an invitation requires a name, and an attempt refused because of the name does not use up the invitation. A recovery link is not used up by an attempt that failed.
- Entry 1: 画面の道 `GET /invite`
  - 認証の種類: `招待の token`
  - 条件: 生きた招待の token のとき、passkey を作る画面を出す
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/register.rs:670-729`
