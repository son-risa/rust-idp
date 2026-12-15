# データモデル: D-006 admins

- 種類: コレクション。欄の数: 1。主キー: "_registry"（固定の 1 文書）
- 単位の注: entries.granted_at(秒)
- つながり: ~> accounts（(entries.account_id) to (accountId)）。accounts の accountId と突き合わせて管理者の印を出し、登録で管理者を止められなくする判定にも使う（`src/web/admin.rs:260; src/web/register.rs:630`）
- 結ばない欄: entries.granted_by: 付けた管理者の accountId。書くだけで引かない
- 形: `admins: [{id:"_registry" @pk, entries:json(string)[{account_id:string, granted_by:string, granted_at:datetime(秒)}]}]`
- 食い違い: entries は Firestore の配列でなく JSON の文字列 1 つ
- 読み書きする操作（確か）: A-038（passkey / 置換）、A-041（アカウント / 止める）、A-043（アカウント / 削除）、A-044（passkey / 削除）、A-045（管理者（admins） / 追加）、A-046（管理者（admins） / 削除）、A-049（アカウント / 一覧）、A-050（アカウント / 取得）
- 横断の表（多くの操作が通る）
- 約束: なし
