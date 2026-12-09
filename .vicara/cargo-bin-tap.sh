#!/usr/bin/env bash
# src/main.rs の bin の試験を、gcp 無し・sqlite 付きで走らせ、結果の行を tap の形に訳す（cargo-tap.sh と同じ訳し方）。
# storage_tests は gcp 無しの binary でだけ組まれるので、--features gcp --lib の走らせ役からは見えない。
set -uo pipefail
cargo test --locked --features sqlite --bin rust-idp -- --test-threads="${LEDGER_TEST_THREADS:-4}" 2>&1 | awk '
/^test .* \.\.\. ok$/     { n++; sub(/^test /, ""); sub(/ \.\.\. ok$/, ""); print "ok " n " - " $0; next }
/^test .* \.\.\. FAILED$/ { n++; f++; sub(/^test /, ""); sub(/ \.\.\. FAILED$/, ""); print "not ok " n " - " $0; next }
/^test result: /          { done = 1 }
END { if (done) { print "# tests " n; print "# fail " f + 0 } }'
