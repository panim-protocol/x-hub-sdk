# Contributing to the X-HUB SDK

## Before you open a PR

- For *protocol* changes (anything that touches the wire) — first
  land an RFC against
  [`panim-protocol/spec`](https://github.com/panim-protocol/spec).
  We won't merge implementation changes that lack a corresponding
  active RFC.
- For *bug fixes* and *internal refactors* — open the PR directly.
- For *new features* that don't change the wire — open a short issue
  first to align on shape.

## Code style

- Rust 2021 edition, `rustfmt` defaults.
- `clippy -D warnings` is enforced in CI.
- `unsafe` blocks must carry a `// SAFETY:` comment.
- Prefer `tokio` for async; avoid spawning a runtime outside `panimd`.
- All errors return `panim_rpc::Error` or `x_hub_runtime::Error`.

## Commit messages

We use [Conventional Commits](https://www.conventionalcommits.org/).
Examples:

- `feat(panim-rpc): add Goodbye reason field`
- `fix(runtime): handle NPU reset during attestation`
- `docs: clarify mTLS pinning in the README`

## DCO

By contributing you agree to the [Developer Certificate of Origin
v1.1](https://developercertificate.org/). Sign off every commit:

```bash
git commit -s -m "fix(rpc): handle Hello timeout cleanly"
```

CI rejects unsigned commits.

## Security

Do **not** open public issues for security findings. Email
`security@panim.app` first. See the
[security model RFC](https://github.com/panim-protocol/spec/blob/main/rfcs/0004-security-model.md)
for the disclosure policy.
