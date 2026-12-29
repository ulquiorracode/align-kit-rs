//! Zero-cost type-level alignment proof for borrowed byte slices.

use core::fmt;
use core::ops::{Deref, DerefMut};

/// Returned when a slice's base pointer does not satisfy the required byte alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MisalignedError {
    /// Actual pointer address.
    pub ptr: usize,
    /// Required power-of-two byte alignment.
    pub required: usize,
}

impl fmt::Display for MisalignedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "pointer 0x{:x} is not aligned to {} bytes",
            self.ptr, self.required
        )
    }
}

impl core::error::Error for MisalignedError {}

/// An immutable byte slice whose base pointer is statically guaranteed to be aligned to `ALIGN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlignedSlice<'a, const ALIGN: usize>(&'a [u8]);

/// A mutable byte slice whose base pointer is statically guaranteed to be aligned to `ALIGN`.
#[derive(Debug, PartialEq, Eq)]
pub struct AlignedSliceMut<'a, const ALIGN: usize>(&'a mut [u8]);

/// 32-byte aligned immutable byte slice (AVX2).
pub type SimdSlice<'a> = AlignedSlice<'a, 32>;
/// 32-byte aligned mutable byte slice (AVX2).
pub type SimdSliceMut<'a> = AlignedSliceMut<'a, 32>;

/// 64-byte aligned immutable byte slice (CPU cache line).
pub type CacheLineSlice<'a> = AlignedSlice<'a, 64>;
/// 64-byte aligned mutable byte slice (CPU cache line).
pub type CacheLineSliceMut<'a> = AlignedSliceMut<'a, 64>;

/// 256-byte aligned immutable byte slice (GPU DMA row/buffer pitch).
pub type DmaSlice<'a> = AlignedSlice<'a, 256>;
/// 256-byte aligned mutable byte slice (GPU DMA row/buffer pitch).
pub type DmaSliceMut<'a> = AlignedSliceMut<'a, 256>;

/// 4096-byte aligned immutable byte slice (OS page).
pub type PageSlice<'a> = AlignedSlice<'a, 4096>;
/// 4096-byte aligned mutable byte slice (OS page).
pub type PageSliceMut<'a> = AlignedSliceMut<'a, 4096>;

impl<'a, const ALIGN: usize> AlignedSlice<'a, ALIGN> {
    const CHECK_ALIGN: () = assert!(
        ALIGN > 0 && ALIGN.is_power_of_two(),
        "AlignedSlice ALIGN must be a non-zero power of two"
    );

    /// Validates alignment once and wraps `slice`.
    #[inline]
    pub fn try_from_slice(slice: &'a [u8]) -> Result<Self, MisalignedError> {
        let () = Self::CHECK_ALIGN;
        let addr = slice.as_ptr() as usize;
        if addr & (ALIGN - 1) != 0 {
            return Err(MisalignedError {
                ptr: addr,
                required: ALIGN,
            });
        }
        Ok(Self(slice))
    }

    /// Wraps `slice` without checking alignment.
    ///
    /// # Safety
    /// The caller must guarantee `(slice.as_ptr() as usize) % ALIGN == 0`.
    #[inline(always)]
    pub const unsafe fn from_slice_unchecked(slice: &'a [u8]) -> Self {
        let () = Self::CHECK_ALIGN;
        Self(slice)
    }

    /// Returns the underlying byte slice.
    #[inline(always)]
    pub const fn as_slice(&self) -> &'a [u8] {
        self.0
    }

    /// Extracts an aligned subslice at `[offset..offset + len]`, validating `offset % ALIGN == 0`
    /// and bounds once.
    #[inline]
    pub fn subslice_aligned(&self, offset: usize, len: usize) -> Result<Self, MisalignedError> {
        let end = offset.checked_add(len).ok_or(MisalignedError {
            ptr: self.0.as_ptr() as usize,
            required: ALIGN,
        })?;
        if end > self.0.len() || (offset & (ALIGN - 1)) != 0 {
            return Err(MisalignedError {
                ptr: (self.0.as_ptr() as usize).wrapping_add(offset),
                required: ALIGN,
            });
        }
        // SAFETY: `self.0` base is aligned to `ALIGN`, and `offset % ALIGN == 0`.
        Ok(unsafe { Self::from_slice_unchecked(&self.0[offset..end]) })
    }

    /// Zero-copy casts the aligned slice to `&T` when `align_of::<T>() <= ALIGN`.
    #[cfg(feature = "zerocopy")]
    #[inline]
    pub fn cast_ref<T>(&self) -> Option<&'a T>
    where
        T: zerocopy::FromBytes + zerocopy::Immutable + zerocopy::KnownLayout,
    {
        const {
            assert!(
                core::mem::align_of::<T>() <= ALIGN,
                "target type alignment exceeds AlignedSlice ALIGN"
            );
        }
        T::ref_from_bytes(self.0).ok()
    }

    /// Zero-copy casts the aligned slice to `&[T]` when `align_of::<T>() <= ALIGN`.
    #[cfg(feature = "zerocopy")]
    #[inline]
    pub fn cast_slice<T>(&self) -> Option<&'a [T]>
    where
        T: zerocopy::FromBytes + zerocopy::Immutable,
    {
        const {
            assert!(
                core::mem::align_of::<T>() <= ALIGN,
                "target type alignment exceeds AlignedSlice ALIGN"
            );
        }
        <[T] as zerocopy::FromBytes>::ref_from_bytes(self.0).ok()
    }
}

impl<'a, const ALIGN: usize> Deref for AlignedSlice<'a, ALIGN> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a, const ALIGN: usize> AlignedSliceMut<'a, ALIGN> {
    const CHECK_ALIGN: () = assert!(
        ALIGN > 0 && ALIGN.is_power_of_two(),
        "AlignedSliceMut ALIGN must be a non-zero power of two"
    );

    /// Validates alignment once and wraps mutable `slice`.
    #[inline]
    pub fn try_from_slice(slice: &'a mut [u8]) -> Result<Self, MisalignedError> {
        let () = Self::CHECK_ALIGN;
        let addr = slice.as_ptr() as usize;
        if addr & (ALIGN - 1) != 0 {
            return Err(MisalignedError {
                ptr: addr,
                required: ALIGN,
            });
        }
        Ok(Self(slice))
    }

    /// Wraps mutable `slice` without checking alignment.
    ///
    /// # Safety
    /// The caller must guarantee `(slice.as_ptr() as usize) % ALIGN == 0`.
    #[inline(always)]
    pub const unsafe fn from_slice_unchecked(slice: &'a mut [u8]) -> Self {
        let () = Self::CHECK_ALIGN;
        Self(slice)
    }

    /// Returns an immutable aligned view.
    #[inline(always)]
    pub fn as_aligned(&self) -> AlignedSlice<'_, ALIGN> {
        AlignedSlice(self.0)
    }

    /// Returns the underlying mutable byte slice.
    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.0
    }
}

impl<'a, const ALIGN: usize> Deref for AlignedSliceMut<'a, ALIGN> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a, const ALIGN: usize> DerefMut for AlignedSliceMut<'a, ALIGN> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
    }
}
