extern crate test;

use test::{black_box, Bencher};

#[bench]
fn bench_clone(bencher: &mut Bencher) {
    let string = BenchStringType::from("hello world! hello rust! hello flexible-string!");
    bencher.iter(|| string.clone())
}

#[bench]
fn bench_from_str(bencher: &mut Bencher) {
    bencher.iter(|| {
        BenchStringType::from(black_box("hello world! hello rust! hello flexible-string!"))
    })
}

#[bench]
fn bench_push(bencher: &mut Bencher) {
    bencher.iter(|| {
        BenchStringType::new().push(black_box('r'));
    })
}

#[bench]
fn bench_push_str(bencher: &mut Bencher) {
    bencher.iter(|| {
        BenchStringType::new().push_str(black_box("hello"));
    })
}

#[bench]
fn bench_clone_16b(bencher: &mut Bencher) {
    let owned = "0123456789abcdef".to_owned();
    let string = BenchStringType::from(owned.as_str());
    bencher.iter(|| string.clone())
}

#[bench]
fn bench_clone_128b(bencher: &mut Bencher) {
    let owned = "0123456789abcdef".repeat(8);
    let string = BenchStringType::from(owned.as_str());
    bencher.iter(|| string.clone())
}

#[bench]
fn bench_from_string_16b(bencher: &mut Bencher) {
    // `src.clone()` is paid by both the before/after sides, so the delta
    // isolates the cost of `From<String>`
    let src = String::from("0123456789abcdef");
    bencher.iter(|| BenchStringType::from(black_box(src.clone())))
}

#[bench]
fn bench_from_string_1k(bencher: &mut Bencher) {
    let src = "x".repeat(1024);
    bencher.iter(|| BenchStringType::from(black_box(src.clone())))
}

#[bench]
fn bench_push_str_many_short(bencher: &mut Bencher) {
    // 7B x 30 = 210 bytes, stays within the 250-byte stack buffer
    bencher.iter(|| {
        let mut s = BenchStringType::new();
        for _ in 0..30 {
            s.push_str(black_box("0123456"));
        }
        s
    })
}

#[bench]
fn bench_push_str_many(bencher: &mut Bencher) {
    // simulates a formatter writing a long record fragment by fragment:
    // crosses the 250-byte stack capacity at the 7th push, then keeps growing
    // on the heap
    bencher.iter(|| {
        let mut s = BenchStringType::new();
        for _ in 0..20 {
            s.push_str(black_box("2026-08-30 12:00:00.000 INFO  [main] "));
        }
        s
    })
}

#[bench]
fn bench_extend_fragments(bencher: &mut Bencher) {
    let parts = ["2026-08-30 ", "12:00:00.000 ", "INFO ", "my_logger", "hello payload"];
    bencher.iter(|| parts.iter().copied().collect::<BenchStringType>())
}

#[bench]
fn bench_extend_fragments_many(bencher: &mut Bencher) {
    // 8B x 64 = 512 bytes, exercises the stack-to-heap upgrade in `extend`
    let parts = ["abcdefgh"; 64];
    bencher.iter(|| parts.iter().copied().collect::<BenchStringType>())
}
