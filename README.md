# PANIM X-HUB SDK

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-181818)](#license)
[![Status: alpha](https://img.shields.io/badge/status-alpha-d5fbe0)](#status)
[![Protocol: 1.4](https://img.shields.io/badge/protocol-1.4-22d35b)](https://github.com/panim-protocol/spec)

Operator SDK for the **PANIM X-HUB**. Two crates:

- [`panim-rpc`](crates/panim-rpc) — the wire-level codec, message
  types, and `Hello`/`Heartbeat` state machine described in
  [protocol spec RFC-0002](https://github.com/panim-protocol/spec/blob/main/rfcs/0002-message-types.md).
- [`x-hub-runtime`](crates/x-hub-runtime) — the embedded runtime that
  binds `panim-rpc` to the NPU driver, attestation co-processor, and
  the systemd-style supervisor on the X-HUB image.

The SDK is intended for **partners and self-hosters integrating the
X-HUB image at the board level**. End-user operators don't touch it —
their device ships with a signed binary that already embeds this code.

## Status

The SDK is **alpha**. The wire format is stable; the public Rust API
is not. Expect breaking changes between minor versions until we
publish `0.10.0`.

| Crate          | Version  | API stability |
|----------------|----------|---------------|
| `panim-rpc`    | 0.6.1    | partial       |
| `x-hub-runtime`| 0.4.0    | unstable      |

## Quickstart

```bash
# Requires rustc 1.79+ and pkg-config + libsodium-dev
cargo install --path crates/panim-rpc --features=cli
panim-rpc handshake --endpoint mesh.eu-central.panim.app:7443
```

A successful handshake prints:

```
[ok] mesh.eu-central.panim.app:7443
     remote-id  98a1-…-bc77
     attested   x-hub-2.3.1 (sha256 ec4f…)
     rtt        38 ms
```

Run a node end-to-end:

```bash
cargo run --example hello-node -- --keypair ./node.key
```

See [`examples/`](examples/) for register, hello-node, heartbeat-loop.

## Architecture inside a single X-HUB

```
+--------------------------------------+
|             systemd-pid 1            |
|                                      |
|  panimd  --→ x-hub-runtime           |
|              ├── panim-rpc           |
|              ├── npu-driver (vendor) |
|              └── attest-co (TEE)     |
+--------------------------------------+
              │
              │  mTLS 1.3
              ▼
       Mesh router · region
```

`panimd` is a single binary. Everything else is statically linked.
The image is built reproducibly from a `Nixpkgs` pin recorded in
`flake.lock` (not yet in this repository).

## Building

```bash
cargo build --workspace --release
cargo test  --workspace
cargo fmt -- --check
cargo clippy --workspace -- -D warnings
```

CI runs the above on `ubuntu-22.04` and `macos-14` for every PR,
plus a `cross`-based build for `aarch64-unknown-linux-musl`
(the X-HUB target).

## Contributing

Pull requests welcome. Please read [`CONTRIBUTING.md`](CONTRIBUTING.md)
for the code style and DCO sign-off requirement.

For protocol-level changes, file an RFC against
[`panim-protocol/spec`](https://github.com/panim-protocol/spec)
first — implementation lands here only after the RFC is `rfc:active`.

## License

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT License ([`LICENSE-MIT`](LICENSE-MIT))

at your option.
