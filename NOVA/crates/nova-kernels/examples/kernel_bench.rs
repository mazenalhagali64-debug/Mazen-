//! Simple repeatable microbenchmark for NOVA's portable CPU reference kernels.
//!
//! Run with: cargo run --release -p nova-kernels --example kernel_bench

use std::hint::black_box;
use std::time::{Duration, Instant};

use nova_kernels::{matmul_f32, quantized_dot_i8};

fn measure<F: FnMut()>(label: &str, iterations: u32, mut operation: F) {
    for _ in 0..5 {
        operation();
    }

    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    let elapsed = start.elapsed();
    let average = elapsed / iterations;

    println!(
        "{label}: iterations={iterations}, total={:?}, average_per_iteration={:?}",
        elapsed, average
    );
}

fn main() {
    const M: usize = 64;
    const K: usize = 64;
    const N: usize = 64;

    let a = vec![0.25_f32; M * K];
    let b = vec![0.5_f32; K * N];
    let qa = vec![3_i8; 16_384];
    let qb = vec![-2_i8; 16_384];

    measure("matmul_f32_64x64", 100, || {
        let result = matmul_f32(
            black_box(&a),
            black_box(&b),
            M,
            K,
            N,
        )
        .expect("valid matrix dimensions");
        black_box(result);
    });

    measure("quantized_dot_i8_16384", 10_000, || {
        let result = quantized_dot_i8(
            black_box(&qa),
            black_box(&qb),
            0.1,
            0.1,
        )
        .expect("matching vector lengths");
        black_box(result);
    });

    // Keep Duration referenced in this example's output contract explicit.
    let _minimum_reportable_duration = Duration::ZERO;
}
