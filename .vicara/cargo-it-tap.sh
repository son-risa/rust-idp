#!/usr/bin/env bash
# tests/ の結合試験 fido_conformance_gate を走らせ、結果の行を tap の形に訳す（cargo-tap.sh と同じ訳し方）。
# この binary は環境変数を書き換えるので、lib の試験とは別の process で走る。--lib の走らせ役からは見えない。
set -uo pipefail
cargo test --locked --features gcp --test fido_conformance_gate 2>&1 | awk '
/^test .* \.\.\. ok$/     { n++; sub(/^test /, ""); sub(/ \.\.\. ok$/, ""); print "ok " n " - " $0; next }
/^test .* \.\.\. FAILED$/ { n++; f++; sub(/^test /, ""); sub(/ \.\.\. FAILED$/, ""); print "not ok " n " - " $0; next }
/^test result: /          { done = 1 }
END { if (done) { print "# tests " n; print "# fail " f + 0 } }'
