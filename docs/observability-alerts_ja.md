<!-- source: observability-alerts.md@30b916beb557 -->
# 検知の土台: アラート可能イベントと閾値の警報（ZT Behavioral monitoring / Foundation）

[Zero Trust 自己評価](./zero-trust-assessment.md) の領域4（Behavioral monitoring）**Foundation tier** の実体。
枠組みの Foundation は「**期待される挙動を手で定義**し、**逸脱に閾値ベースのアラート**を張る」こと。

rust-idp は Cloud Run + Cloud Logging 上で動くため（サービス名は 2026-11 に `rust-op` から `rust-idp` へ変えた。旧サービスを消すまで、実際の指標と警報は両方の名前を見る）、責務は2つに分かれる:
- **アプリ（コード, 実装済）**: アラート可能なセキュリティイベントを構造化ログで一貫して emit する。
- **監視（Cloud Monitoring, config）**: そのイベントに log-based metric ＋閾値アラートポリシーを張る。

**アプリ側の信号は既に揃っている**（下表）。本書はその信号の意味・期待ベースライン・警報の張り方を定義する。
**しきい値・窓・通知先の値は公開しない**（本書には、どの警報が何を見るかだけを書く）。
アプリ内アラートは作らない（Cloud Monitoring 側で閾値を持つのが Foundation の形）。

> Enterprise/Advanced（自動 first-pass triage・統計的異常検知・SOAR）は対象外。本書は Foundation（信号＋閾値）まで。

## アラート可能イベント（アプリが emit 済み）

tracing-json 構造: イベント名は `jsonPayload.fields.event`、付随フィールドも `jsonPayload.fields.*`、
span 由来（request_id）は `jsonPayload.span.request_id`。severity は tracing level に対応（WARN→`WARNING` / ERROR→`ERROR`）。

| event | severity | 何の信号 | 期待ベースライン |
|---|---|---|---|
| `client_auth_failed` | WARN | token endpoint のクライアント認証失敗＝**資格情報攻撃/鍵不整合** | ほぼ 0（confidential client は正しい鍵を持つ） |
| `login_failed` | WARN | passkey 認証失敗＝**ブルートフォース/不正試行** | login_success に対し小比率 |
| `kms_sign_failed` | ERROR | 署名鍵の署名失敗＝**完全性/可用性の毀損**（A2） | **0** |
| `http_request` (status≥500) | INFO | サーバ内部エラー＝**可用性** | ほぼ 0 |
| `dcr_client_registered` | INFO | 動的クライアント登録＝**登録の濫用**（IAT 漏洩時） | 稀（IAT ゲート/手動） |
| `token_issued` | INFO | トークン発行量＝**異常な発行スパイク** | 平常のベースライン量 |

補助シグナル: `http_request` の `latency_ms`（dwell/性能）、`login_success`/`token_issued` の量（正常ベースライン）。
**PII**: `token_issued`/`login_success` の `fields.sub` は**擬似化済**（`h:...` の安定相関トークン。`web::pseudonymize_sub`、
平文メールはログに残らない）。subject 単位の相関は擬似化トークンで可能。逆引きは `LOG_PSEUDONYM_KEY` 設定時の
salt＋候補照合で（未設定時は平文 SHA256 ゆえ推測耐性は弱い）。

## 期待ベースライン（「正常」の手定義 = Foundation）

- `kms_sign_failed`・5xx は **0 が正常**。
- `client_auth_failed` は **ほぼ 0**（confidential client は private_key_jwt の正しい鍵を持つ）。継続的な発生＝鍵不整合か攻撃。
- `login_failed` は `login_success` に対し**小比率**。比率の上昇＝資格情報攻撃の兆候。
- `dcr_client_registered` は**稀**（IAT ゲート）。連続発生＝IAT 漏洩の疑い。
- `token_issued` は**平常量**。桁違いの急増＝異常。

## Cloud Monitoring への張り方（実行 snippet・適用はゲート）

通知先（メール/Slack 等）の選択は運用判断なので、**ポリシー作成は明示指示で行う**（デプロイと同様にゲート）。
以下は project `fido2-8b943`・service `api` 前提。

### 1) log-based counter metric（イベントを数える）

```sh
# 例: client_auth_failed を数える counter metric
gcloud logging metrics create rust_op_client_auth_failed \
  --project=fido2-8b943 \
  --description="token endpoint client auth failures (credential attack signal)" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="client_auth_failed"'

# kms_sign_failed（正常なら 0 件。知らせる件数は監視の設定にだけ置く）
gcloud logging metrics create rust_op_kms_sign_failed \
  --project=fido2-8b943 \
  --description="KMS signing failures (integrity/availability)" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="kms_sign_failed"'

# 5xx（http_request の status>=500）
gcloud logging metrics create rust_op_http_5xx \
  --project=fido2-8b943 \
  --description="server-side 5xx rate" \
  --log-filter='resource.type="cloud_run_revision" resource.labels.service_name="rust-idp" jsonPayload.fields.event="http_request" jsonPayload.fields.status>=500'
```

`login_failed` / `dcr_client_registered` も同様に `jsonPayload.fields.event="..."` で作成。

### 2) 閾値アラートポリシー（通知先 = 要ユーザ選択）

各 metric に、窓内の件数がしきい値を超えたら知らせる policy を張る。しきい値・窓・通知先は運用で決め、本書には書かない。
形（`<...>` は非公開の値を入れる）:

```sh
gcloud alpha monitoring policies create \
  --project=fido2-8b943 \
  --display-name="rust-idp: KMS sign failed" \
  --condition-display-name="kms_sign_failed" \
  --condition-filter='metric.type="logging.googleapis.com/user/rust_op_kms_sign_failed" resource.type="cloud_run_revision"' \
  --condition-threshold-value=<THRESHOLD> \
  --condition-threshold-comparison=COMPARISON_GT \
  --condition-threshold-duration=<DURATION> \
  --aggregation='{"alignmentPeriod":"<WINDOW>","perSeriesAligner":"ALIGN_SUM"}' \
  --notification-channels=<CHANNEL>
```

`client_auth_failed`・`login_failed`・`http_5xx` も同じ形で作る。

## 何が done で何が残るか（正直）

- **done（コード, 本番稼働）**: アラート可能なセキュリティイベントの構造化 emit。request_id 相関（[Step3](./zero-trust-assessment.md)）。
- **done（本書, config 定義）**: 期待ベースライン・log-based metric/アラートポリシーの定義と実行 snippet（しきい値の値は非公開）。
- **done（Cloud Monitoring に適用・重複排除済 2026-06-09, project fido2-8b943）**: 既存の "OP:" アラート基盤（2026-06-02 構築）に統合。当初 `rust_op_*`/`rust-op:` で作ったが既存 `op_*`/`OP:` と重複したため**削除**し、欠けていた2つだけ "OP:" 命名で追加。**上の snippet は汎用例で、実体のメトリクス/ポリシー名は `op_`/`OP:`**。
  - アラートポリシー 7本（すべて `OP:`。しきい値・窓・通知先は非公開。2026-12-07 に一覧で確かめた）:
    - `OP: auth failure spike` — `client_auth_failed` と `login_failed` の件数（既存。認証失敗の複合）
    - `OP: 5xx error spike` — 5xx の件数（既存）
    - `OP: signing key unavailable (fail-closed startup abort)`（既存。起動時の署名鍵 fail-closed）
    - `OP: KMS sign failed (runtime)` — `kms_sign_failed` の件数（**追加**。実行時の署名失敗）
    - `OP: DCR registration spike` — `dcr_client_registered` の件数（**追加**）
    - `OP: token issuance spike` — `token_issued` の件数（2026-12-07 **追加**。NF-17 の出来事のうち、これだけ警報が無かった）
    - `OP: refresh token reuse (theft / family revoked)`（既存。NF-17 の出来事の外）
  - log-based metric（`op_`）: `op_client_auth_failed` / `op_login_failed` / `op_token_issued`（既存）＋ `op_kms_sign_failed` / `op_dcr_registered`（追加）
  - 通知チャネル: email（確認済み）。宛先は非公開。
- **done（end-to-end 実証 2026-06-09）**: テストでクレデンシャルスタッフィング（`/token` に繰り返し認証失敗）→ `op_client_auth_failed` 集計 → `OP: auth failure spike` 発火 → **email の配信**を確認。失敗イベントは窓から抜けて自動 resolve。
- **残（Enterprise/Advanced, 対象外）**: 自動 first-pass triage・統計的異常検知・agentic SOAR・不変監査ログ。
