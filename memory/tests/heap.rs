//! How much heap the hues of a picture use, for pictures of three sizes. Nothing else in kasane uses the heap.
//!
//! A global allocator counts the allocations, the bytes allocated and the most bytes held at once while one call runs. The
//! counts depend only on the input, so they are pinned exactly rather than timed, and one extra allocation fails the test.
//! What is held at once grows with the number of bins, not with the number of colours.
//!
//! `realloc` and `alloc_zeroed` keep the default bodies, which go through `alloc` and `dealloc`, so a reallocation counts
//! as a new allocation: the pinned numbers are those of this allocator, not of the system's.
//!
//! The counters are global, so this file holds a single test: two tests in one binary would run on two threads and count
//! each other's allocations. An allocation whose memory is never used can be removed by the compiler in an optimized
//! build, and is then not seen.

use kasane::hue::{ChromaticRange, HueHistogram, MainHueOptions};
use kasane::{Srgb8, f32 as single, f64::Oklch};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::num::NonZeroU16;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to `System` unchanged; the counters only observe.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract for `alloc` is passed on as it is.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(layout.size(), Relaxed);
            let now = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract for `dealloc` is passed on as it is.
        unsafe { System.dealloc(p, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// What one call used: allocations, bytes allocated in all, and the most bytes held at once
/// above what was held when it started.
#[derive(Debug, PartialEq, Eq)]
struct Use {
    allocations: usize,
    bytes: usize,
    peak: usize,
}

fn measure(f: impl FnOnce()) -> Use {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    let (count, bytes) = (COUNT.load(Relaxed), BYTES.load(Relaxed));
    f();
    Use {
        allocations: COUNT.load(Relaxed) - count,
        bytes: BYTES.load(Relaxed) - bytes,
        peak: PEAK.load(Relaxed) - base,
    }
}

fn used(allocations: usize, bytes: usize, peak: usize) -> Use {
    Use {
        allocations,
        bytes,
        peak,
    }
}

#[test]
fn heap_use_is_pinned_for_three_sizes() {
    let chromatic = ChromaticRange {
        min_chroma: 0.03,
        lightness: 0.15..=0.97,
    };
    let options = MainHueOptions {
        min_bins_apart: 3,
        bins_each_side: 1,
    };
    // Pixels, and the bytes allocated for the main hues with 36 and with 360 bins: more main hues, more bytes
    for (n, few, many) in [
        (1_024_u32, 1_568, 13_280),
        (8_192, 1_600, 13_280),
        (65_536, 1_600, 13_568),
    ] {
        // Spread over all colours of the screen
        let pixels: Vec<Srgb8> = (0..n)
            .map(|k| Srgb8::from_argb(k.wrapping_mul(2_654_435_761) >> 8))
            .collect();
        let mut sum = 0;
        let colors = measure(|| {
            for &p in black_box(&pixels) {
                let there = single::Oklch::from(single::Oklab::from(p));
                sum += u32::from(single::Oklch { c: 0.4, ..there }.to_srgb8().r);
            }
        });
        black_box(sum);
        assert_eq!(colors, used(0, 0, 0), "OKLCH and the gamut, {n} colours");

        let colors: Vec<Oklch> = pixels.into_iter().map(Oklch::from).collect();
        for (bins, counted, picked) in [
            (36, used(2, 576, 576), used(9, few, 768)),
            (360, used(2, 5_760, 5_760), used(15, many, 6_144)),
        ] {
            let mut histogram = None;
            let bins = NonZeroU16::new(bins).unwrap();
            let used = measure(|| histogram = Some(HueHistogram::new(colors.iter().copied(), bins, &chromatic)));
            assert_eq!(used, counted, "the histogram, {n} colours, {bins} bins");
            let histogram = histogram.unwrap();
            let used = measure(|| {
                black_box(histogram.main_hues(black_box(options)));
            });
            assert_eq!(used, picked, "the main hues, {n} colours, {bins} bins");
        }
    }
}
