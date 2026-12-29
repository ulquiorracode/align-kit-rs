//! Compile-time aligned typed vector (`alloc` feature).

use alloc::alloc::{Layout, alloc, dealloc, handle_alloc_error, realloc};
use core::fmt;
use core::ops::{Deref, DerefMut};
use core::ptr::{self, NonNull};
use core::slice;

/// A contiguous, growable vector of `T` whose base pointer is aligned to `max(ALIGN, align_of::<T>())`.
///
/// Zero-sized types (`size_of::<T>() == 0`) are rejected at compile time.
pub struct AlignedVec<T, const ALIGN: usize> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

/// 32-byte aligned vector (AVX2 SIMD).
pub type SimdVec<T> = AlignedVec<T, 32>;

/// 64-byte aligned vector (CPU cache line).
pub type CacheLineVec<T> = AlignedVec<T, 64>;

// SAFETY: `AlignedVec` owns its elements exclusively, matching `Vec<T>`.
unsafe impl<T: Send, const ALIGN: usize> Send for AlignedVec<T, ALIGN> {}
// SAFETY: Shared references only expose `&[T]`, matching `Vec<T>`.
unsafe impl<T: Sync, const ALIGN: usize> Sync for AlignedVec<T, ALIGN> {}

impl<T, const ALIGN: usize> AlignedVec<T, ALIGN> {
    const EFF_ALIGN: usize = if ALIGN > core::mem::align_of::<T>() {
        ALIGN
    } else {
        core::mem::align_of::<T>()
    };

    const CHECK_INVARIANTS: () = {
        assert!(
            ALIGN > 0 && ALIGN.is_power_of_two(),
            "AlignedVec ALIGN must be a non-zero power of two"
        );
        assert!(
            core::mem::size_of::<T>() > 0,
            "AlignedVec does not support zero-sized types"
        );
    };

    #[inline(always)]
    fn dangling() -> NonNull<T> {
        let () = Self::CHECK_INVARIANTS;
        // SAFETY: `EFF_ALIGN` is a non-zero power of two >= `align_of::<T>()`.
        unsafe { NonNull::new_unchecked(Self::EFF_ALIGN as *mut T) }
    }

    #[inline(always)]
    fn layout(cap: usize) -> Layout {
        let () = Self::CHECK_INVARIANTS;
        let bytes = cap
            .checked_mul(core::mem::size_of::<T>())
            .expect("AlignedVec byte size overflow");
        Layout::from_size_align(bytes, Self::EFF_ALIGN).expect("AlignedVec layout overflow")
    }

    /// Creates an empty aligned vector without allocating.
    #[inline]
    pub const fn new() -> Self {
        let () = Self::CHECK_INVARIANTS;
        // SAFETY: `EFF_ALIGN` is non-zero and aligned for `T`.
        Self {
            ptr: unsafe { NonNull::new_unchecked(Self::EFF_ALIGN as *mut T) },
            len: 0,
            cap: 0,
        }
    }

    /// Creates an empty aligned vector with at least `cap` elements of capacity.
    pub fn with_capacity(cap: usize) -> Self {
        if cap == 0 {
            return Self::new();
        }
        let layout = Self::layout(cap);
        // SAFETY: `layout.size() > 0` and alignment is a valid power of two >= `align_of::<T>()`.
        let raw = unsafe { alloc(layout) };
        let ptr = NonNull::new(raw.cast::<T>()).unwrap_or_else(|| handle_alloc_error(layout));
        Self { ptr, len: 0, cap }
    }

    /// Returns the number of initialized elements.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the vector contains no elements.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the allocated capacity in elements.
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        self.cap
    }

    /// Returns an immutable slice of initialized elements.
    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: `self.ptr` is valid and aligned for `self.len` initialized elements of `T`.
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// Returns a mutable slice of initialized elements.
    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: `self.ptr` is uniquely owned and valid for `self.len` initialized elements.
        unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }

    /// Reserves capacity for at least `additional` more elements.
    pub fn reserve(&mut self, additional: usize) {
        let required = self
            .len
            .checked_add(additional)
            .expect("AlignedVec capacity overflow");
        if required <= self.cap {
            return;
        }
        let new_cap = required.max(self.cap.saturating_mul(2)).max(4);
        let new_layout = Self::layout(new_cap);

        let raw = if self.cap == 0 {
            // SAFETY: `new_layout.size() > 0`.
            unsafe { alloc(new_layout) }
        } else {
            let old_layout = Self::layout(self.cap);
            // SAFETY: `self.ptr` was allocated with `old_layout`.
            unsafe {
                realloc(
                    self.ptr.as_ptr().cast::<u8>(),
                    old_layout,
                    new_layout.size(),
                )
            }
        };

        self.ptr = NonNull::new(raw.cast::<T>()).unwrap_or_else(|| handle_alloc_error(new_layout));
        self.cap = new_cap;
    }

    /// Appends `value` to the end of the vector.
    pub fn push(&mut self, value: T) {
        if self.len == self.cap {
            self.reserve(1);
        }
        // SAFETY: `self.len < self.cap`, so destination slot is valid and uninitialized.
        unsafe {
            ptr::write(self.ptr.as_ptr().add(self.len), value);
        }
        self.len += 1;
    }

    /// Removes and returns the last element, or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: `self.len` now points to the last initialized element.
        Some(unsafe { ptr::read(self.ptr.as_ptr().add(self.len)) })
    }

    /// Drops all initialized elements without deallocating backing memory.
    pub fn clear(&mut self) {
        let len = self.len;
        self.len = 0;
        // SAFETY: `0..len` are initialized and valid to drop in place.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), len));
        }
    }

    /// Appends all elements from `slice` (for `T: Copy`).
    pub fn extend_from_slice(&mut self, slice: &[T])
    where
        T: Copy,
    {
        if slice.is_empty() {
            return;
        }
        self.reserve(slice.len());
        // SAFETY: `reserve` guarantees capacity for `slice.len()` elements.
        unsafe {
            ptr::copy_nonoverlapping(slice.as_ptr(), self.ptr.as_ptr().add(self.len), slice.len());
        }
        self.len += slice.len();
    }
}

impl<T, const ALIGN: usize> Default for AlignedVec<T, ALIGN> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const ALIGN: usize> Drop for AlignedVec<T, ALIGN> {
    fn drop(&mut self) {
        self.clear();
        if self.cap != 0 {
            let layout = Self::layout(self.cap);
            // SAFETY: `self.ptr` was allocated with `layout`.
            unsafe { dealloc(self.ptr.as_ptr().cast::<u8>(), layout) };
            self.ptr = Self::dangling();
            self.cap = 0;
        }
    }
}

impl<T, const ALIGN: usize> Deref for AlignedVec<T, ALIGN> {
    type Target = [T];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl<T, const ALIGN: usize> DerefMut for AlignedVec<T, ALIGN> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl<T: fmt::Debug, const ALIGN: usize> fmt::Debug for AlignedVec<T, ALIGN> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
    }
}
