#!/usr/bin/env bash
# NF-6（0 台から 3 台）と NF-12 の最小 0 台を、配る script の上で見る。GCP には問い合わせない。
# 見ること:
#   1. lib_cloud_run.sh の SCALE_FLAGS が最小 0・最大 3 の 1 行だけ
#   2. lib_cloud_run.sh の gcloud run deploy がどれも "${SCALE_FLAGS[@]}" を渡す
#   3. staging（deploy_staging.sh）と本番（promote.sh・rollback.sh）がその関数を通して配り、
#      ほかの script・workflow が gcloud run deploy を直に打たず、台数の flag を別に渡さない
set -euo pipefail
cd "$(dirname "$0")/.."

LIB=scripts/lib_cloud_run.sh
WANT='SCALE_FLAGS=(--min-instances=0 --max-instances=3)'
errors=0
err() { echo "NG: $*" >&2; errors=$((errors + 1)); }

# 行末の \ でつないだ続きを 1 行にし、注釈の行を除く
joined() { awk '/^[[:space:]]*#/ {next} { if (sub(/\\$/, "")) { buf = buf $0; next } print buf $0; buf = "" }' "$1"; }

assigns="$(joined "$LIB" | grep -E '^[[:space:]]*SCALE_FLAGS=' || true)"
if [[ "$assigns" != "$WANT" ]]; then
  err "${LIB} の SCALE_FLAGS が「${WANT}」の 1 行でない:"$'\n'"${assigns:-（無い）}"
fi

deploys="$(joined "$LIB" | grep -E '^[[:space:]]*gcloud run deploy ' || true)"
n=0
while IFS= read -r line; do
  [[ -z "$line" ]] && continue
  n=$((n + 1))
  # shellcheck disable=SC2016
  [[ "$line" == *'"${SCALE_FLAGS[@]}"'* ]] || err "${LIB} の gcloud run deploy が SCALE_FLAGS を渡さない: ${line}"
done <<<"$deploys"
# deploy_image_verified と deploy_source_verified の 2 つ
[[ "$n" -eq 2 ]] || err "${LIB} の gcloud run deploy が 2 か所でない（${n} か所）"

for fn in deploy_image_verified deploy_source_verified; do
  grep -qE "^${fn}\(\)" "$LIB" || err "${LIB} に ${fn} が無い"
done
grep -qE '^new_revision="\$\(deploy_source_verified "\$STAGING_SERVICE"\)"' scripts/deploy_staging.sh \
  || err "staging（deploy_staging.sh）が deploy_source_verified で配っていない"
grep -qE '^deploy_image_verified "\$PROD_SERVICE" ' scripts/promote.sh \
  || err "本番（promote.sh）が deploy_image_verified で配っていない"
grep -qE '^deploy_image_verified "\$PROD_SERVICE" ' scripts/rollback.sh \
  || err "本番の戻し（rollback.sh）が deploy_image_verified で配っていない"

others=(scripts/*.sh .github/workflows/*.yml)
for f in "${others[@]}"; do
  [[ "$f" == "$LIB" || "$f" == scripts/check-scale.sh ]] && continue
  if joined "$f" | grep -E '^[[:space:]]*(-[[:space:]]*)?(run:[[:space:]]*)?gcloud run (deploy|services (update|replace))' >/dev/null; then
    err "${f} が gcloud run deploy / services update を直に打つ（台数を lib_cloud_run.sh の外で決めうる）"
  fi
  if grep -nE -- '--(min|max)-instances' "$f" >/dev/null; then
    err "${f} が台数の flag を持つ"
  fi
done

if [[ "$errors" -gt 0 ]]; then
  exit 1
fi
echo "OK: 配る経路（staging・本番）は ${WANT#SCALE_FLAGS=} で配る"
