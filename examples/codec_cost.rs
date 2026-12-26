//! CPU-only regression baseline. Run with cargo run --release --example codec_cost.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::{hint::black_box, time::Instant};
static CALLS: AtomicUsize = AtomicUsize::new(0);
struct Counter;
#[global_allocator]
static ALLOCATOR: Counter = Counter;
// SAFETY: every allocation and deallocation is forwarded unchanged to System.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
fn measure(name: &str, n: usize, mut f: impl FnMut() -> usize) {
    let mut bytes = 0;
    black_box(f());
    CALLS.store(0, Relaxed);
    let start = Instant::now();
    for _ in 0..n {
        bytes += black_box(f());
    }
    let calls = CALLS.load(Relaxed) / n;
    println!(
        "{name} alloc_calls={calls} bytes={} ns_per_roundtrip={}",
        bytes / n,
        start.elapsed().as_nanos() / n as u128
    );
}
fn main() {
    for len in [5, 256, 16384] {
        let data = vec![0xab; len];
        let key = b"demo/key";
        let n = if len > 1000 { 5000 } else { 100000 };
        measure("binary", n, || {
            let b = koris_protocol::put(black_box(key), black_box(&data), None).unwrap();
            let p = koris_protocol::read_put(black_box(&b)).unwrap();
            assert_eq!(p.value, data);
            assert_eq!(p.key, key);
            b.len()
        });
        measure("old-json", n, || {
            let b=serde_json::to_vec(&serde_json::json!({"op":"kv.put","body":{"key":STANDARD.encode(black_box(key)),"value":STANDARD.encode(black_box(&data))}})).unwrap();
            let v: serde_json::Value = serde_json::from_slice(black_box(&b)).unwrap();
            assert_eq!(
                STANDARD
                    .decode(v["body"]["value"].as_str().unwrap())
                    .unwrap(),
                data
            );
            assert_eq!(
                STANDARD.decode(v["body"]["key"].as_str().unwrap()).unwrap(),
                key
            );
            b.len()
        });
    }
}
