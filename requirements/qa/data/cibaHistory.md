# Data model: D-009 cibaHistory
- Page: https://docs.amate.ai/idp/requirements/#dm-D-009

- Kind: コレクション. Columns: 8. Primary key: auth_req_id
- Unlinked column: 文書 id: cibaRequests の auth_req_id を写す。要求は解決の後に消えるので引かない
- Unlinked column: account: 引く鍵は access token の accountId で、accounts を引かない
- Unlinked column: clientId: 一覧に出すだけで clients を引かない
- Shape: `cibaHistory: [{auth_req_id:string @pk, account:string, clientId:string, scope:string, bindingMessage:string, outcome:"approved"|"denied"|"expired", resolvedAt:timestamp, expireAt:timestamp, authorizationDetails:string(JSON)?}]`
- Operations that read or write it (sure): A-020 (CIBA の要求（ciba） / 一覧), A-021 (CIBA の要求（ciba/history） / 一覧), A-024 (CIBA の要求（ciba） / 承認する), A-025 (CIBA の要求（ciba） / 拒否する), A-069 (期限の切れた記録 / 掃除する)
- Promises: none
