#!/usr/bin/env bash
# cargo test の結果の行を tap の形（ratchet の走らせ役 output: tap）に訳す。
# 走り切った回だけ「# tests N」「# fail M」を出す。build が落ちた回は何も出さず、ratchet は died と読む。
set -uo pipefail
cargo test --locked --features gcp --lib -- --test-threads="${LEDGER_TEST_THREADS:-4}" 2>&1 | awk '
/^test .* \.\.\. ok$/     { n++; sub(/^test /, ""); sub(/ \.\.\. ok$/, ""); print "ok " n " - " $0; next }
/^test .* \.\.\. FAILED$/ { n++; f++; sub(/^test /, ""); sub(/ \.\.\. FAILED$/, ""); print "not ok " n " - " $0; next }
/^test result: /          { done = 1 }
END { if (done) { print "# tests " n; print "# fail " f + 0 } }'
