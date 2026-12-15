# 設定: deploy

## ST-035 deploy:配備の形
- 置き場: 配備。範囲: 配備全体。変えられる人: 運用者。変え方: 無し（Dockerfile・rust-toolchain.toml・Cargo.toml を直して build し直し、配備し直す）。種類: infra
- 既定: Dockerfile と rust-toolchain.toml の行どおり
- 効き方: 実行の OS は Debian trixie-slim、言語は Rust 1.100.0（edition 2024）、枠組みは axum 0.8・tokio 1。gcp の feature で build した 1 本の binary を Cloud Run のコンテナとして PORT=8080 で動かし（scripts/lib_cloud_run.sh の gcloud run deploy --source）、台の数は repo で固定せず、保存先を Firestore に置いて台をまたぐ前提で動く。
- 効き先: ④土台（確か）
- 読む所: `Dockerfile:6; Dockerfile:16; Dockerfile:22; Dockerfile:26; rust-toolchain.toml:3; Cargo.toml:4; Cargo.toml:38; Cargo.toml:42; scripts/lib_cloud_run.sh:198; src/gcp.rs:73-80`
- 約束: なし
