# Data model: D-022 refreshFamilyRevocations
- Page: https://docs.amate.ai/idp/requirements/#dm-D-022

- Kind: コレクション. Columns: 1. Primary key: familyId
- Shape: `refreshFamilyRevocations: [{familyId:string @pk, expiresAt:timestamp}]`
- Operations that read or write it (sure): A-009 (token（access・refresh・ID） / 発行する)
- Promises: none
