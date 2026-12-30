# Architecture & Memory Safety Invariants

This document specifies the low-level memory layout contracts, safety invariants, and design rationale behind `align-kit`.

## 1. Separation of Concerns

`align-kit` strictly separates **memory alignment primitives** from **CPU instruction set intrinsics**:
- `align-kit` has **zero** dependency on `silicon-kit` or any platform-specific intrinsic crate.
- Core primitives (`AlignedSlice`, `CachePadded`, `AlignedStack`) are pure `#![no_std]` with zero heap allocator requirements.
- Heap containers (`AlignedBuf`, `AlignedVec`) are gated behind `feature = "alloc"`.

## 2. Type-Level Alignment Proof (`AlignedSlice` / `AlignedSliceMut`)

`AlignedSlice<'a, const ALIGN: usize>` enforces two invariants:
1. **Compile-time**: `ALIGN > 0 && ALIGN.is_power_of_two()` via an evaluated `const` assertion.
2. **Construction-time**: `(slice.as_ptr() as usize) & (ALIGN - 1) == 0`, validated once at the boundary (`try_from_slice`) or guaranteed by construction from `AlignedBuf` / `AlignedStack`.

With `feature = "zerocopy"`, `cast_ref::<T>()` and `cast_slice::<T>()` additionally enforce `const { assert!(align_of::<T>() <= ALIGN) }` at compile time, preventing impossible alignment casts from compiling.

## 3. Heap Allocation Invariants (`AlignedBuf` & `AlignedVec`)

- **Zero-Capacity Dangling Pointers**: When `cap == 0`, `ptr` is initialized to `NonNull::new_unchecked(ALIGN as *mut u8)` (or `EFF_ALIGN as *mut T`). Neither `alloc::alloc::alloc` nor `alloc::alloc::dealloc` is ever called with a zero-sized `Layout`.
- **Layout Overflow Protection**: All capacity calculations use `checked_add` / `checked_mul` and `Layout::from_size_align`, panicking cleanly rather than triggering undefined behavior.
- **Exact Deallocation Layout**: `Drop` reconstructs the exact `Layout` (`(self.cap, ALIGN)` or `(self.cap * size_of::<T>(), EFF_ALIGN)`) passed to `alloc` / `realloc`.
- **Element Drop Safety (`AlignedVec<T, ALIGN>`)**: `Drop` invokes `ptr::drop_in_place` over `0..self.len` before calling `dealloc`, supporting arbitrary non-`Copy` types with destructors. Zero-sized types (`size_of::<T>() == 0`) are rejected at compile time to keep pointer arithmetic and layout sizing unambiguous.

## 4. Cross-Architecture False-Sharing Protection (`CachePadded<T>`)

- On **`x86_64`** (and non-`aarch64` targets): `#[repr(align(64))]` matches the 64-byte L1D cache line.
- On **`aarch64`**: `#[repr(align(128))]` accounts for 128-byte cache-line pairs on Apple Silicon (M-series) and ARM Neoverse L2 spatial prefetchers, preventing false sharing between adjacent producer/consumer atomics.

## 5. Stable Rust Aligned Stack Arrays (`AlignedStack<N, A>`)

Stable Rust 1.85 does not yet allow `#[repr(align(CONST))]` with const generic parameters. `AlignedStack` achieves identical zero-overhead alignment on stable Rust using a zero-sized marker array:

```rust
#[repr(C)]
pub struct AlignedStack<const N: usize, A: Alignment = Align64> {
    _align: [A; 0],
    data: [u8; N],
}
```

Because `[A; 0]` has size `0` and alignment `align_of::<A>()`, `size_of::<AlignedStack<N, A>>() == N` (when `N` is a multiple of `A::ALIGN`) and `align_of::<AlignedStack<N, A>>() == A::ALIGN`.
