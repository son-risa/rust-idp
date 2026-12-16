# Data model: D-019 nonces
- Page: https://docs.amate.ai/idp/requirements/#dm-D-019

- Kind: コレクション. Columns: 1. Primary key: "<種類>:<jti>"（dpop:・cjwt:・jar:）
- Unlinked column: 文書 id の jti: 外から来た JWT の id。指す表が無い
- Shape: `nonces: [{key:string @pk, expiresAt:timestamp}]`
- Operations that read or write it (sure): A-003 (認可の要求（authorize） / 追加), A-009 (token（access・refresh・ID） / 発行する), A-015 (認可の要求の預け（par） / 追加), A-019 (CIBA の要求（backchannel-authentication） / 追加)
- Cross-cutting table (many operations pass through it)
- Promises: none
