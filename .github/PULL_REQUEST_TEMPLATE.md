### Summary

High-level context and motivation for this change.

### Changes

- **Core (`no_std`)**:
- **Alloc (`AlignedBuf` / `AlignedVec`)**:
- **Docs / CI**:

### Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo check --no-default-features`
- [ ] `cargo check --no-default-features --features alloc`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`
- [ ] `cargo test --all-features`
- [ ] Every `unsafe` block includes a `// SAFETY:` explanation
