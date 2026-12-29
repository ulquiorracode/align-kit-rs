//! Aligned fixed-size stack byte arrays for stable Rust (`no_std`, no `alloc`).

use core::ops::{Deref, DerefMut};

mod sealed {
    pub trait Sealed {}
}

/// Marker trait for compile-time byte alignments on stable Rust.
pub trait Alignment: sealed::Sealed + Copy {
    /// Alignment in bytes (power of two).
    const ALIGN: usize;
}

/// 16-byte alignment marker (SSE / NEON).
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(16))]
pub struct Align16;
impl sealed::Sealed for Align16 {}
impl Alignment for Align16 {
    const ALIGN: usize = 16;
}

/// 32-byte alignment marker (AVX2).
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(32))]
pub struct Align32;
impl sealed::Sealed for Align32 {}
impl Alignment for Align32 {
    const ALIGN: usize = 32;
}

/// 64-byte alignment marker (CPU cache line).
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(64))]
pub struct Align64;
impl sealed::Sealed for Align64 {}
impl Alignment for Align64 {
    const ALIGN: usize = 64;
}

/// 256-byte alignment marker (GPU DMA).
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(256))]
pub struct Align256;
impl sealed::Sealed for Align256 {}
impl Alignment for Align256 {
    const ALIGN: usize = 256;
}

/// 4096-byte alignment marker (OS page).
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(4096))]
pub struct Align4096;
impl sealed::Sealed for Align4096 {}
impl Alignment for Align4096 {
    const ALIGN: usize = 4096;
}

/// Fixed-size stack byte array aligned to `A::ALIGN` with zero size overhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct AlignedStack<const N: usize, A: Alignment = Align64> {
    _align: [A; 0],
    data: [u8; N],
}

/// 32-byte aligned stack array.
pub type SimdStack<const N: usize> = AlignedStack<N, Align32>;

/// 64-byte aligned stack array.
pub type CacheLineStack<const N: usize> = AlignedStack<N, Align64>;

impl<const N: usize, A: Alignment> AlignedStack<N, A> {
    /// Creates a zero-initialized aligned stack array.
    #[inline(always)]
    pub const fn zeroed() -> Self {
        Self {
            _align: [],
            data: [0u8; N],
        }
    }

    /// Wraps an existing byte array in an aligned stack container.
    #[inline(always)]
    pub const fn new(data: [u8; N]) -> Self {
        Self { _align: [], data }
    }

    /// Returns an immutable byte slice.
    #[inline(always)]
    pub const fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Returns a mutable byte slice.
    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data
    }
}

impl<const N: usize, A: Alignment> Deref for AlignedStack<N, A> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<const N: usize, A: Alignment> DerefMut for AlignedStack<N, A> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}
