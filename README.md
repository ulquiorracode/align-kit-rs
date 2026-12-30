# align-kit

Minimal, `#![no_std]` aligned memory primitives for high-throughput Rust systems.

[![CI](https://github.com/ulquiorracode/align-kit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ulquiorracode/align-kit-rs/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![no_std](https://img.shields.io/badge/no__std-supported-success)](Cargo.toml)
[![MSRV: 1.85](https://img.shields.io/badge/MSRV-1.85-orange.svg)](Cargo.toml)

## Overview

`align-kit` isolates heap layout math, power-of-two alignment invariants, and cross-architecture cache-line padding into a single zero-dependency `#![no_std]` core crate. It solves the standard `Vec<u8>` alignment limitation so binary containers, SIMD pipelines, and `zerocopy` views can rely on static alignment guarantees instead of runtime padding hacks.

For deep memory layout invariants, zero-size allocation rules, and `SAFETY` contracts, see [ARCHITECTURE.md](ARCHITECTURE.md).

## Primitives & Feature Flags

| Primitive | Aliases | Feature | Purpose |
| :--- | :--- | :--- | :--- |
| `AlignedSlice<'a, A>` / `AlignedSliceMut<'a, A>` | `SimdSlice` (32B), `CacheLineSlice` (64B), `DmaSlice` (256B), `PageSlice` (4096B) | core (`no_std`) | Type-level proof that `(ptr as usize) % A == 0`; optional `zerocopy` `cast_ref` / `cast_slice` |
| `AlignedBuf<A>` | `CacheLineBuf` (64B), `DmaBuf` (256B), `PageBuf` (4096B) | `alloc` | Growable aligned byte buffer with `push_zeroes`, `align_to`, and optional `std::io::Write` |
| `AlignedVec<T, A>` | `SimdVec<T>` (32B), `CacheLineVec<T>` (64B) | `alloc` | Typed vector aligned to `max(A, align_of::<T>())` with full `Drop` safety |
| `CachePadded<T>` | — | core (`no_std`) | False-sharing protection (`64B` on `x86_64`, `128B` on `aarch64`) |
| `AlignedStack<N, A>` | `SimdStack<N>` (32B), `CacheLineStack<N>` (64B) | core (`no_std`) | Fixed-size aligned stack byte array on stable Rust 1.85 |

### Cargo Features

| Feature | Default | Description |
| :--- | :--- | :--- |
| `alloc` | Yes | Enables `AlignedBuf<A>` and `AlignedVec<T, A>` |
| `std` | Yes | Implies `alloc`; implements `std::io::Write` for `AlignedBuf<A>` |
| `zerocopy` | Yes | Enables `cast_ref::<T>()` and `cast_slice::<T>()` on `AlignedSlice` |

Use `default-features = false` for pure `#![no_std]` with zero dependencies and no allocator.

## Quick Start

```rust
use align_kit::{CacheLineBuf, CachePadded, DmaBuf, SimdVec};
use core::sync::atomic::AtomicUsize;

// 64-byte cache-line aligned container builder
let mut buf = CacheLineBuf::with_capacity(256);
buf.extend_from_slice(b"HEADER");
buf.align_to(64);
assert_eq!(buf.as_ptr() as usize % 64, 0);

// 256-byte GPU DMA aligned buffer
let dma = DmaBuf::zeroed(1024);
assert_eq!(dma.as_ptr() as usize % 256, 0);

// 32-byte AVX2 aligned typed vector
let mut vec: SimdVec<u32> = SimdVec::with_capacity(8);
vec.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
assert_eq!(vec.as_ptr() as usize % 32, 0);

// False-sharing-free atomic (64B on x86_64, 128B on aarch64)
let head = CachePadded::new(AtomicUsize::new(0));
```

## Ecosystem Integration

`align-kit` is designed as an orthogonal foundational layer alongside:
- [`silicon-kit`](https://github.com/ulquiorracode/silicon-kit-rs) — hardware ISA intrinsics, `CpuCaps`, SIMD, and streaming stores
- [`wire-ring`](https://github.com/ulquiorracode/wire-ring-rs) — lock-free SPSC ring buffer using `CachePadded`
- [`flat-formats-asset`](https://github.com/flat-formats-rs/flat-formats-asset) & [`flat-formats-demo`](https://github.com/flat-formats-rs/flat-formats-demo) — `PageBuf` / `DmaBuf` / `CacheLineBuf` zero-copy binary containers
- [`stitch-data`](https://github.com/stitch-rs/stitch-data) — columnar telemetry and framing engine

## Verification

```bash
cargo fmt --all -- --check
cargo check --no-default-features
cargo check --no-default-features --features alloc
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo test --all-features
```

## Contributing & Security

- Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before submitting PRs.
- Report security issues via [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE).
