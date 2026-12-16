# Objects × operations × permissions: 端末の通知先（ciba/fcm-tokens）

## A-022 端末の通知先（ciba/fcm-tokens） × 追加
- Page: https://docs.amate.ai/idp/requirements/#op-A-022
- Type: 追加. Operation: (none). Original name: (none). Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-015 fcmTokens (sure), D-027 fcmDevices (sure)
- Promises: PRM-128 (RD-128), PRM-131 (RD-131)
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-131: A device's push token belongs to the user who registered it last, and approval notices reach a device only for that user. When another user registers the same token, notices for the previous user no longer go to that device, including through a registration left in the old form. A user keeps at most 10 devices, newest first. Deleting an account removes all of that user's device registrations and leaves other users' devices alone.
- Entry 1: API の道 `POST /ciba/fcm-tokens`
  - 認証の種類: `access token`
  - 条件: token の本人の通知先として保存する
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:157-184`

## A-073 端末の通知先（ciba/fcm-tokens） × 削除
- Page: https://docs.amate.ai/idp/requirements/#op-A-073
- Type: 削除. Operation: (none). Original name: (none). Via: 尋ねた人
- Permissions: 匿名 断 / 利用者 (自分の物) 可 / 利用者 (自分のでない物) 口無し / 管理者 (自分の物) 可 / 管理者 (自分のでない物) 口無し / RP (自分の物) 該当しない / RP (自分のでない物) 該当しない / 仕組み 該当しない
- When refused: 断る
- External systems: X-03 (Firestore), X-04 (GCP のメタデータサーバ)
- Tables written: D-015 fcmTokens (sure), D-027 fcmDevices (sure)
- Promises: PRM-128 (RD-128), PRM-132 (RD-132)
- Requirement detail RD-128: The approval endpoints (/ciba/pending, /ciba/history, registering and deleting /ciba/fcm-tokens, and the access-token path of /ciba/{auth_req_id}/passkey-options and /reject) accept only an access token whose scope has ciba:approve and whose client's current registration still allows ciba:approve. Any other token is refused with 403 even for the same user, and neither the request nor the notification targets change. If an Authorization header is present, even a broken one, the request does not fall back to the cookie path.
- Requirement detail RD-132: Deleting a notification target (DELETE /ciba/fcm-tokens) removes a token only when the calling user owns it. For another user's token or an unknown token it still answers 204 and removes nothing, so it does not reveal whether the token is registered. If the device store cannot be read or written, it answers 500 rather than saying the token is gone.
- Entry 1: API の道 `DELETE /ciba/fcm-tokens`
  - 認証の種類: `access token`
  - 条件: token の本人が登録した通知先だけを消す。ほかの人の token・知らない token にも 204 を返し、有無を漏らさない
  - 確かめ方: handler を読んだ
  - 根拠: `src/web/ciba.rs:193-213, src/fcm.rs:146-161`
