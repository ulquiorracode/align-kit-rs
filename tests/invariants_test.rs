use align_kit::{
    Align32, Align256, Align4096, AlignedBuf, AlignedSlice, AlignedSliceMut, AlignedStack,
    AlignedVec, CacheLineBuf, CacheLineStack, CacheLineVec, CachePadded, DmaBuf, MisalignedError,
    PageBuf, SimdStack, SimdVec,
};
use core::mem::{align_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn test_aligned_slice_validation_and_error() {
    let buf = CacheLineBuf::zeroed(128);
    let ok = AlignedSlice::<64>::try_from_slice(&buf).expect("aligned 64B");
    assert_eq!(ok.len(), 128);

    let err = AlignedSlice::<64>::try_from_slice(&buf[1..]).expect_err("misaligned by 1");
    assert_eq!(
        err,
        MisalignedError {
            ptr: buf.as_ptr() as usize + 1,
            required: 64
        }
    );

    let mut mbuf = CacheLineBuf::zeroed(64);
    let mut mslice = AlignedSliceMut::<64>::try_from_slice(&mut mbuf).expect("aligned mut 64B");
    mslice[0] = 0xAA;
    assert_eq!(mslice.as_aligned()[0], 0xAA);
}

#[test]
fn test_aligned_buf_growth_and_aliases() {
    let mut b = CacheLineBuf::new();
    assert!(b.is_empty());
    assert_eq!((b.as_ptr() as usize) % 64, 0);

    b.extend_from_slice(b"hello");
    b.align_to(64);
    assert_eq!(b.len(), 64);
    assert!(b[5..64].iter().all(|&x| x == 0));
    b.extend_from_slice(&[0x42u8; 1024]);
    assert_eq!(b.len(), 1088);
    assert_eq!((b.as_ptr() as usize) % 64, 0);
    let aligned = b.as_aligned_slice();
    assert_eq!(aligned.len(), 1088);
    let sub = aligned.subslice_aligned(64, 16).expect("aligned subslice");
    assert_eq!(sub.as_slice(), &[0x42u8; 16]);
    assert!(aligned.subslice_aligned(1, 16).is_err());
    b.push_zeroes(4);
    assert_eq!(b.len(), 1092);

    let d = DmaBuf::zeroed(512);
    assert_eq!((d.as_ptr() as usize) % 256, 0);

    let p = PageBuf::zeroed(128);
    assert_eq!((p.as_ptr() as usize) % 4096, 0);

    let c = b.clone();
    assert_eq!(c, b);
    assert_eq!((c.as_ptr() as usize) % 64, 0);
}

#[cfg(feature = "zerocopy")]
#[test]
fn test_aligned_buf_zerocopy_cast_align64() {
    use zerocopy::{FromBytes, Immutable, KnownLayout};

    #[repr(C, align(64))]
    #[derive(Debug, Clone, Copy, FromBytes, KnownLayout, Immutable)]
    struct Node64 {
        values: [u32; 16],
    }

    let buf = AlignedBuf::<64>::zeroed(128);
    let nodes = buf.as_aligned_slice().cast_slice::<Node64>().expect("cast");
    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes.as_ptr() as usize) % 64, 0);
}

#[test]
fn test_aligned_vec_drop_and_alignment() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct DropCounter(u32);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }

    DROPS.store(0, Ordering::Relaxed);
    {
        let mut v: AlignedVec<DropCounter, 64> = AlignedVec::new();
        for i in 0..32 {
            v.push(DropCounter(i));
        }
        assert_eq!(v.len(), 32);
        assert_eq!((v.as_ptr() as usize) % 64, 0);
        let popped = v.pop().expect("pop");
        assert_eq!(popped.0, 31);
        drop(popped);
        assert_eq!(DROPS.load(Ordering::Relaxed), 1);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), 32);

    let mut sv: SimdVec<u32> = SimdVec::new();
    sv.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!((sv.as_ptr() as usize) % 32, 0);

    let mut cv: CacheLineVec<u64> = CacheLineVec::with_capacity(4);
    cv.push(99);
    assert_eq!((cv.as_ptr() as usize) % 64, 0);
}

#[test]
fn test_cache_padded_alignment() {
    let expected = if cfg!(target_arch = "aarch64") {
        128
    } else {
        64
    };
    assert_eq!(align_of::<CachePadded<u64>>(), expected);
    let mut p = CachePadded::new(10u64);
    *p += 5;
    assert_eq!(p.into_inner(), 15);
}

#[test]
fn test_aligned_stack_layout() {
    assert_eq!(align_of::<AlignedStack<128, Align32>>(), 32);
    assert_eq!(size_of::<AlignedStack<128, Align32>>(), 128);
    assert_eq!(align_of::<CacheLineStack<128>>(), 64);
    assert_eq!(size_of::<CacheLineStack<128>>(), 128);
    assert_eq!(align_of::<AlignedStack<256, Align256>>(), 256);
    assert_eq!(align_of::<AlignedStack<4096, Align4096>>(), 4096);

    let mut s = SimdStack::<64>::zeroed();
    s[0] = 7;
    assert_eq!((s.as_ptr() as usize) % 32, 0);
    assert_eq!(s.as_slice()[0], 7);
}
