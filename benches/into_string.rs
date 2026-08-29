#![feature(test)]

//! Benchmarks for converting a heap-variant `FlexibleString` back into an
//! owned `String`. Before `into_string` existed, the available idioms were
//! `String::from(&*s)` / `s.to_string()`, both of which allocate a new buffer
//! and copy the whole string even though the heap variant already owns one.

extern crate test;

use flexible_string::FlexibleString;
use test::{black_box, Bencher};

type Fs = FlexibleString<250>;

#[bench]
fn bench_heap_1k_via_from_deref(bencher: &mut Bencher) {
    let long = "x".repeat(1000);
    let s = Fs::from(long.as_str());
    bencher.iter(|| String::from(&*s.clone()))
}

#[bench]
fn bench_heap_1k_via_to_string(bencher: &mut Bencher) {
    let long = "x".repeat(1000);
    let s = Fs::from(long.as_str());
    bencher.iter(|| s.clone().to_string())
}

#[bench]
fn bench_heap_1k_via_into_string(bencher: &mut Bencher) {
    let long = "x".repeat(1000);
    let s = Fs::from(long.as_str());
    bencher.iter(|| s.clone().into_string())
}

#[bench]
fn bench_stack_49b_via_into_string(bencher: &mut Bencher) {
    let s = Fs::from("hello world! hello rust! hello flexible-string!");
    bencher.iter(|| s.clone().into_string())
}
