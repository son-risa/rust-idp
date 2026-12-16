# Credits / Acknowledgements

rust-idp is an independent Rust implementation. **It does not copy source code from other projects.**
It does, however, rely on the open-source projects below as the source of its architecture ideas, as behavior oracles and as reference implementations. Whether or not copyright law requires it, we acknowledge them here out of respect and for transparency.

(The licenses of the dependency crates are managed separately in `Cargo.toml` / `Cargo.lock` and `deny.toml`.
This file covers the sources of design ideas and the references / oracles.)

---

## node-oidc-provider — source of the design (architecture)

rust-idp's Provider registry design maps node-oidc-provider's internal decomposition
(`actions` / `grants` / `client_auth` / `response_modes` / `adapters`) onto **concept traits plus implementations**
(all names and code are an independent Rust implementation; no source is copied verbatim).
Comments in the code that say a part "corresponds to" something in node-oidc-provider mark this mapping.

- Project: https://github.com/panva/node-oidc-provider
- License: MIT

```
The MIT License (MIT)

Copyright (c) 2015 Filip Skokan

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.
```

## SimpleWebAuthn (@simplewebauthn/server) — WebAuthn / MDS3 behavior oracle and reference

Used in the TypeScript implementation that preceded rust-idp, and referred to as a **behavior oracle (checking expected results)** for FIDO2 Server Conformance and MDS3 support. No source is copied.

- Project: https://github.com/MasterKale/SimpleWebAuthn
- Author: Matthew Miller (MasterKale)
- License: MIT

## webauthn-rs / webauthn-rs-core (Kanidm) — WebAuthn verification reference and oracle

rust-idp **does not use** it, because rust-idp implements WebAuthn verification itself in pure Rust on RustCrypto.
It was referred to for design comparison and as a verification oracle. No source is copied.

- Project: https://github.com/kanidm/webauthn-rs
- License: MPL-2.0
- Note: MPL-2.0's file-level copyleft applies when the MPL source itself is modified and redistributed.
  rust-idp does not include webauthn-rs source, so referring to it creates no MPL-2.0 obligation.

---

## Cryptography and dependency libraries

rust-idp delegates cryptographic primitives such as signing and verification to **RustCrypto crates** (no OpenSSL, `openssl = 0`).
The cryptography of outbound TLS (rustls) uses ring. ring contains C and assembly.
The main cryptography libraries and their SPDX licenses:

| Library | Use | License |
|---|---|---|
| p256 / p384 | ECDSA (ES256/ES384), P-256/P-384 | Apache-2.0 OR MIT |
| rsa | RSA verification (RS256/RS1) | MIT OR Apache-2.0 |
| ed25519-dalek / curve25519-dalek | EdDSA (Ed25519) | BSD-3-Clause |
| sha2 / sha1 | SHA-256/384 / SHA-1 | MIT OR Apache-2.0 |
| ciborium | CBOR (COSE / attestation) | Apache-2.0 |
| x509-cert / der / spki / const-oid | X.509 certificate chains | Apache-2.0 OR MIT |
| ecdsa / signature / elliptic-curve / digest | signature, curve and hash abstractions | Apache-2.0 OR MIT |
| subtle | constant-time comparison | BSD-3-Clause |
| base64 / zeroize | encoding / zeroing | MIT OR Apache-2.0 |

All are permissive (no copyleft) and compatible with rust-idp's MIT license. The complete list of **every runtime dependency crate**
with its SPDX license is in [`THIRD-PARTY-LICENSES.md`](./THIRD-PARTY-LICENSES.md)
(when distributing binaries to third parties, generate the full license texts and NOTICE files with `cargo about` or a similar tool).

---

## Standards / verification tools

- OpenID Connect Core / Discovery, FAPI 2.0, RFC 6749/7591/7636/8628/9101/9126/9207/9449/9470, WebAuthn (W3C), FIDO2 / MDS3 — rust-idp implements these specifications; they are public specifications, not copyrighted "expression".
- Kani (model checking) / proptest — used for tests and verification (managed in Cargo as dependencies).
