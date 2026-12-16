---
name: spec-qa-rust-idp
description: Use when asked about the functions, permissions, screens, settings, external systems, data, steps or requirements of rust-idp (repo son-risa/rust-idp). Answers "can someone in this role do this operation?", "which screen is it on?", "which setting applies?", "which outside systems does it connect to?", "where is it recorded?" and "is this behavior guaranteed?" from the rust-idp seven lists, requirement details and promise ledger.
---

# Answering questions about rust-idp

The req-tools script (qa/generate.ts) built this folder from the seven lists, requirement details and promise ledger of son-risa/rust-idp. Do not edit it by hand (CI turns red). Text written by people goes in `manual/`.

## Reading order

1. Read `answering.md`. The answering rules are the same for every system.
2. Read `index.md` and follow it to the files that fit the question.
3. Follow "Rules for rust-idp alone" below.

## Rules for rust-idp alone

- Numbers starting with `P-` on a requirement detail's "From rows:" line (P-SINGLEUSE, P-CKEY and so on) are not rows of the seven lists. They are premises of the formal verification. Their meaning is in the premise table of `formal/README.md` at the repo root and in `docs/verification-map.md` (neither is in this folder). When you cite one, write "formal-verification premise P-..." so it is not mistaken for a row of the seven lists. Where only this folder can be read, do not guess what the premise says; answer that it is a formal-verification premise number and that its meaning is in rust-idp's formal/README.md.
- Production runs on Google Cloud (Cloud Run). Production setting values (where keys are kept, monitoring thresholds and so on) are written neither in this folder nor in the public documents. For a question whose answer changes with production values, follow the environment item of "answering.md": ask, or write the answer under the default values and which settings change it.

## Written by people

(none)
