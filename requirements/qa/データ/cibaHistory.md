# データモデル: D-009 cibaHistory

- 種類: コレクション。欄の数: 8。主キー: auth_req_id
- 結ばない欄: 文書 id: cibaRequests の auth_req_id を写す。要求は解決の後に消えるので引かない
- 結ばない欄: account: 引く鍵は access token の accountId で、accounts を引かない
- 結ばない欄: clientId: 一覧に出すだけで clients を引かない
- 形: `cibaHistory: [{auth_req_id:string @pk, account:string, clientId:string, scope:string, bindingMessage:string, outcome:"approved"|"denied"|"expired", resolvedAt:timestamp, expireAt:timestamp, authorizationDetails:string(JSON)?}]`
- 読み書きする操作（確か）: A-020（CIBA の要求（ciba） / 一覧）、A-021（CIBA の要求（ciba/history） / 一覧）、A-024（CIBA の要求（ciba） / 承認する）、A-025（CIBA の要求（ciba） / 拒否する）、A-069（期限の切れた記録 / 掃除する）
- 約束: なし
