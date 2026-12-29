//! Compile-time aligned growable byte buffer (`alloc` feature).

use alloc::alloc::{Layout, alloc, alloc_zeroed, dealloc, handle_alloc_error, realloc};
use core::fmt;
use core::ops::{Deref, DerefMut};
use core::ptr::{self, NonNull};
use core::slice;

use crate::slice::{AlignedSlice, AlignedSliceMut};

/// A contiguous, growable byte buffer whose base pointer is guaranteed aligned to `ALIGN`.
pub struct AlignedBuf<const ALIGN: usize> {
    ptr: NonNull<u8>,
    len: usize,
    cap: usize,
}

/// 64-byte cache-line aligned byte buffer.
pub type CacheLineBuf = AlignedBuf<64>;

/// 256-byte GPU DMA aligned byte buffer.
pub type DmaBuf = AlignedBuf<256>;

/// 4096-byte OS page aligned byte buffer.
pub type PageBuf = AlignedBuf<4096>;

// SAFETY: `AlignedBuf` exclusively owns its heap allocation, identical to `Vec<u8>`.
unsafe impl<const ALIGN: usize> Send for AlignedBuf<ALIGN> {}
// SAFETY: Shared references only expose immutable byte slices, identical to `Vec<u8>`.
unsafe impl<const ALIGN: usize> Sync for AlignedBuf<ALIGN> {}

impl<const ALIGN: usize> AlignedBuf<ALIGN> {
    const CHECK_ALIGN: () = assert!(
        ALIGN > 0 && ALIGN.is_power_of_two(),
        "AlignedBuf ALIGN must be a non-zero power of two"
    );

    #[inline(always)]
    fn dangling() -> NonNull<u8> {
        let () = Self::CHECK_ALIGN;
        // SAFETY: `CHECK_ALIGN` guarantees `ALIGN > 0`, so `ALIGN as *mut u8` is non-null and aligned.
        unsafe { NonNull::new_unchecked(ALIGN as *mut u8) }
    }

    #[inline(always)]
    fn layout(cap: usize) -> Layout {
        let () = Self::CHECK_ALIGN;
        Layout::from_size_align(cap, ALIGN).expect("AlignedBuf layout overflow")
    }

    /// Creates an empty aligned buffer without allocating.
    #[inline]
    pub const fn new() -> Self {
        let () = Self::CHECK_ALIGN;
        // SAFETY: `CHECK_ALIGN` guarantees `ALIGN > 0`.
        Self {
            ptr: unsafe { NonNull::new_unchecked(ALIGN as *mut u8) },
            len: 0,
            cap: 0,
        }
    }

    /// Creates an empty aligned buffer with at least `cap` bytes of capacity.
    pub fn with_capacity(cap: usize) -> Self {
        if cap == 0 {
            return Self::new();
        }
        let layout = Self::layout(cap);
        // SAFETY: `layout.size() == cap > 0` and `ALIGN` is a valid power of two.
        let raw = unsafe { alloc(layout) };
        let ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(layout));
        Self { ptr, len: 0, cap }
    }

    /// Creates a zero-initialized aligned buffer of exactly `len` bytes.
    pub fn zeroed(len: usize) -> Self {
        if len == 0 {
            return Self::new();
        }
        let layout = Self::layout(len);
        // SAFETY: `layout.size() == len > 0` and `ALIGN` is a valid power of two.
        let raw = unsafe { alloc_zeroed(layout) };
        let ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(layout));
        Self { ptr, len, cap: len }
    }

    /// Creates an aligned buffer initialized by copying `data`.
    pub fn from_slice(data: &[u8]) -> Self {
        let mut buf = Self::with_capacity(data.len());
        buf.extend_from_slice(data);
        buf
    }

    /// Returns the number of initialized bytes.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the buffer contains no initialized bytes.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the allocated capacity in bytes.
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        self.cap
    }

    /// Returns a raw pointer guaranteed aligned to `ALIGN`.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }

    /// Returns a mutable raw pointer guaranteed aligned to `ALIGN`.
    #[inline(always)]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    /// Returns an immutable slice of initialized bytes.
    #[inline(always)]
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: `self.ptr` is valid and aligned for `self.len` initialized bytes.
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// Returns a mutable slice of initialized bytes.
    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: `self.ptr` is uniquely owned and valid for `self.len` initialized bytes.
        unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }

    /// Returns an [`AlignedSlice`] view with zero runtime checks.
    #[inline(always)]
    pub fn as_aligned_slice(&self) -> AlignedSlice<'_, ALIGN> {
        // SAFETY: `AlignedBuf` guarantees `self.ptr % ALIGN == 0`.
        unsafe { AlignedSlice::from_slice_unchecked(self.as_slice()) }
    }

    /// Returns an [`AlignedSliceMut`] view with zero runtime checks.
    #[inline(always)]
    pub fn as_aligned_slice_mut(&mut self) -> AlignedSliceMut<'_, ALIGN> {
        // SAFETY: `AlignedBuf` guarantees `self.ptr % ALIGN == 0`.
        unsafe { AlignedSliceMut::from_slice_unchecked(self.as_mut_slice()) }
    }

    /// Clears the buffer without deallocating.
    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Reserves capacity for at least `additional` more bytes.
    pub fn reserve(&mut self, additional: usize) {
        let required = self
            .len
            .checked_add(additional)
            .expect("AlignedBuf capacity overflow");
        if required <= self.cap {
            return;
        }
        let new_cap = required.max(self.cap.saturating_mul(2)).max(ALIGN);
        let new_layout = Self::layout(new_cap);

        let raw = if self.cap == 0 {
            // SAFETY: `new_layout.size() > 0` and `ALIGN` is a valid power of two.
            unsafe { alloc(new_layout) }
        } else {
            let old_layout = Self::layout(self.cap);
            // SAFETY: `self.ptr` was allocated with `old_layout` and `new_cap > self.cap > 0`.
            unsafe { realloc(self.ptr.as_ptr(), old_layout, new_cap) }
        };

        self.ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(new_layout));
        self.cap = new_cap;
    }

    /// Appends all bytes from `data`.
    pub fn extend_from_slice(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        self.reserve(data.len());
        // SAFETY: `reserve` guarantees capacity for `data.len()` bytes.
        unsafe {
            ptr::copy_nonoverlapping(data.as_ptr(), self.ptr.as_ptr().add(self.len), data.len());
        }
        self.len += data.len();
    }

    /// Appends `n` zero bytes.
    pub fn push_zeroes(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        self.reserve(n);
        // SAFETY: `reserve` guarantees capacity for `n` bytes starting at `self.len`.
        unsafe {
            ptr::write_bytes(self.ptr.as_ptr().add(self.len), 0, n);
        }
        self.len += n;
    }

    /// Zero-pads the buffer length up to the next multiple of `align` (must be a power of two).
    #[inline]
    pub fn align_to(&mut self, align: usize) {
        assert!(
            align > 0 && align.is_power_of_two(),
            "align must be a non-zero power of two"
        );
        let rem = self.len & (align - 1);
        if rem != 0 {
            self.push_zeroes(align - rem);
        }
    }
}

#[cfg(feature = "std")]
impl<const ALIGN: usize> std::io::Write for AlignedBuf<ALIGN> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.extend_from_slice(buf);
        Ok(buf.len())
    }

    #[inline]
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<const ALIGN: usize> Default for AlignedBuf<ALIGN> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<const ALIGN: usize> Drop for AlignedBuf<ALIGN> {
    fn drop(&mut self) {
        if self.cap != 0 {
            let layout = Self::layout(self.cap);
            // SAFETY: `self.ptr` was allocated with the exact same `layout`.
            unsafe { dealloc(self.ptr.as_ptr(), layout) };
            self.ptr = Self::dangling();
            self.cap = 0;
            self.len = 0;
        }
    }
}

impl<const ALIGN: usize> Clone for AlignedBuf<ALIGN> {
    fn clone(&self) -> Self {
        Self::from_slice(self.as_slice())
    }
}

impl<const ALIGN: usize> Deref for AlignedBuf<ALIGN> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl<const ALIGN: usize> DerefMut for AlignedBuf<ALIGN> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl<const ALIGN: usize> AsRef<[u8]> for AlignedBuf<ALIGN> {
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<const ALIGN: usize> AsMut<[u8]> for AlignedBuf<ALIGN> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl<const ALIGN: usize> PartialEq for AlignedBuf<ALIGN> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<const ALIGN: usize> Eq for AlignedBuf<ALIGN> {}

impl<const ALIGN: usize> fmt::Debug for AlignedBuf<ALIGN> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlignedBuf")
            .field("align", &ALIGN)
            .field("len", &self.len)
            .field("cap", &self.cap)
            .finish()
    }
}
