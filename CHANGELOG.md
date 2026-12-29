# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-29

### Added

- Initial release of `align-kit` extracted from `silicon-kit`.
- `AlignedSlice` / `AlignedSliceMut` with optional `zerocopy` `cast_ref` / `cast_slice` helpers.
- `AlignedBuf` (`CacheLineBuf`, `DmaBuf`, `PageBuf`) with optional `std::io::Write`.
- `AlignedVec` (`SimdVec`, `CacheLineVec`) with full `Drop` safety.
- `CachePadded<T>` (`64B` x86_64 / `128B` aarch64).
- `AlignedStack<N, A>` (`SimdStack`, `CacheLineStack`) for stable Rust 1.85.
