# Settings: deploy

## ST-035 deploy:配備の形
- Page: https://docs.amate.ai/idp/requirements/#st-ST-035
- Stored in: 配備. Scope: 配備全体. Who can change it: 運用者. How to change it: 無し（Dockerfile・rust-toolchain.toml・Cargo.toml を直して build し直し、配備し直す）. Kind: infra
- Default: Dockerfile と rust-toolchain.toml の行どおり
- Effect: 実行の OS は Debian trixie-slim、言語は Rust 1.100.0（edition 2024）、枠組みは axum 0.8・tokio 1。gcp の feature で build した 1 本の binary を Cloud Run のコンテナとして PORT=8080 で動かし（scripts/lib_cloud_run.sh の gcloud run deploy --source）、台の数は repo で固定せず、保存先を Firestore に置いて台をまたぐ前提で動く。
- Applies to: ④土台 (確か)
- Read at: `Dockerfile:6; Dockerfile:16; Dockerfile:22; Dockerfile:26; rust-toolchain.toml:3; Cargo.toml:4; Cargo.toml:38; Cargo.toml:42; scripts/lib_cloud_run.sh:198; src/gcp.rs:97-104`
- Promises: none
