# align-kit

Minimal `#![no_std]` aligned memory primitives for high-throughput Rust systems.

## Primitives

- `AlignedSlice<'a, A>` / `AlignedSliceMut<'a, A>` (`SimdSlice`, `CacheLineSlice`, `DmaSlice`, `PageSlice`) — zero-cost type-level alignment proof (`no_std`, no `alloc`).
- `AlignedBuf<A>` (`CacheLineBuf`, `DmaBuf`, `PageBuf`) — aligned growable byte buffer (`alloc`).
- `AlignedVec<T, A>` (`SimdVec<T>`, `CacheLineVec<T>`) — aligned typed vector (`alloc`).
- `CachePadded<T>` — false-sharing protection (`64B` on x86_64, `128B` on aarch64) (`no_std`).
- `AlignedStack<N, A>` (`SimdStack<N>`, `CacheLineStack<N>`) — aligned stack byte array (`no_std`).

## Verification

```bash
cargo check --no-default-features
cargo check --no-default-features --features alloc
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT
