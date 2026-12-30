# Roadmap

## v0.1.0 (Shipped)

- [x] Pure `#![no_std]` core primitives: `AlignedSlice` / `AlignedSliceMut`, `CachePadded<T>` (64B x86_64 / 128B aarch64), `AlignedStack<N, A>` (stable Rust 1.85).
- [x] Optional `alloc` containers: `AlignedBuf<A>` (`CacheLineBuf`, `DmaBuf`, `PageBuf`) and `AlignedVec<T, A>` (`SimdVec`, `CacheLineVec`).
- [x] Optional `zerocopy` `cast_ref` / `cast_slice` with compile-time alignment checks.
- [x] Multi-architecture CI (`ubuntu-latest`, `ubuntu-24.04-arm`, `windows-latest`) and supply-chain audit.

## v0.2.0 (Planned)

- [ ] Automated Miri undefined-behavior verification gate in CI.
- [ ] `AlignedSliceMut::subslice_aligned_mut` and `cast_mut` / `cast_slice_mut` helpers.
- [ ] `AlignedBox<T, ALIGN>` for single-object cache-line/page-aligned heap allocations.
- [ ] `proptest` fuzzing suite covering random growth/reallocation/drop sequences.

## v1.0.0 (Target)

- [ ] Frozen public API and semver stability guarantees.
- [ ] Initial `crates.io` publication alongside `silicon-kit` and `wire-ring`.
