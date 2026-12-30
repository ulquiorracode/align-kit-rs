# Contributing to align-kit

Thank you for your interest in contributing to `align-kit`!

## Branching Strategy

- `dev` — Active development branch (default branch for pre-1.0 releases). Target all Pull Requests to `dev`.
- `main` — Stable production releases (`>= v1.0.0`).
- `feat/<name>`, `fix/<name>`, `perf/<name>` — Short-lived feature/fix branches created from `dev`.

## Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<optional-scope>): <imperative description>
```

Allowed types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.

## Safety & Code Quality Standards

- Every `unsafe` block **must** include a `// SAFETY:` comment explaining why all preconditions hold.
- Core primitives must remain `#![no_std]` with zero runtime dependencies.
- Keep commits atomic (one logical change per commit).

## Local Verification Checklist

Before opening a Pull Request, ensure all checks pass with zero warnings:

```bash
cargo fmt --all -- --check
cargo check --no-default-features
cargo check --no-default-features --features alloc
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo test --all-features
```
