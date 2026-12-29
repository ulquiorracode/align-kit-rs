//! # align-kit
//!
//! Minimal `#![no_std]` aligned memory primitives for high-throughput Rust systems:
//! - [`AlignedSlice`] / [`AlignedSliceMut`] — zero-cost type-level alignment proof (`no_std`, no `alloc`)
//! - [`AlignedBuf`] (`CacheLineBuf`, `DmaBuf`, `PageBuf`) — aligned growable byte buffer (`alloc`)
//! - [`AlignedVec`] (`SimdVec`, `CacheLineVec`) — aligned typed vector (`alloc`)
//! - [`CachePadded`] — false-sharing protection (`64B` on x86_64, `128B` on aarch64) (`no_std`)
//! - [`AlignedStack`] (`SimdStack`, `CacheLineStack`) — aligned stack byte array (`no_std`)

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod padded;
pub mod slice;
pub mod stack;

#[cfg(feature = "alloc")]
pub mod buf;
#[cfg(feature = "alloc")]
pub mod vec;

pub use padded::CachePadded;
pub use slice::{
    AlignedSlice, AlignedSliceMut, CacheLineSlice, CacheLineSliceMut, DmaSlice, DmaSliceMut,
    MisalignedError, PageSlice, PageSliceMut, SimdSlice, SimdSliceMut,
};
pub use stack::{
    Align16, Align32, Align64, Align256, Align4096, AlignedStack, Alignment, CacheLineStack,
    SimdStack,
};

#[cfg(feature = "alloc")]
pub use buf::{AlignedBuf, CacheLineBuf, DmaBuf, PageBuf};
#[cfg(feature = "alloc")]
pub use vec::{AlignedVec, CacheLineVec, SimdVec};
