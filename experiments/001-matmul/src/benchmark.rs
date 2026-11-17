use std::{  hint::black_box, time::{Duration, Instant}};

use rand::{RngExt, SeedableRng, rngs::StdRng};
use tensor::Matrix;

pub struct BenchmarkResult {
    pub size: usize,
    pub measurements: Vec<Duration>,
    pub median: Duration,
}


fn median(measurements: &[Duration]) -> Duration {

    assert!(!measurements.is_empty(), "Need at least one measurment!");

    let mut sorted = measurements.to_vec();
    sorted.sort();

    let middle = sorted.len() / 2;

    if sorted.len() % 2 == 1{
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2
    }
}


fn benchmark_size(
    size: usize,
    warmups: usize,
    repetitions: usize,
    seed: Option<u64>,
) -> BenchmarkResult {

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(42));
    let data_a: Vec<f32> = (0..size*size).map(|_| rng.random_range(-1.0..1.0)).collect();
    let data_b: Vec<f32> = (0..size*size).map(|_| rng.random_range(-1.0..1.0)).collect();

    let a = Matrix::from_vec(size, size, data_a).unwrap();
    let b = Matrix::from_vec(size, size, data_b).unwrap();

    for _ in 0..warmups {
        let result = black_box(&a).matmul(black_box(&b)).unwrap();
        black_box(&result);
    }

    let mut measurements: Vec<Duration> = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
 
        let result = black_box(&a).matmul(black_box(&b)).unwrap();
        black_box(&result);

        let end = start.elapsed();

        measurements.push(end);
    }

    let median = median(&measurements);

    BenchmarkResult { size, measurements, median }
}


pub fn run_benchmark(
    sizes: &[usize],
    warmups: usize,
    repetitions: usize,
    seed: impl Into<Option<u64>>,
) -> Vec<BenchmarkResult>{

    assert!(repetitions > 0, "Need at least one repetition!");

    let seed = seed.into();

    let mut results = Vec::with_capacity(sizes.len());
    for &size in sizes {
        results.push(benchmark_size(size, warmups, repetitions, seed));
    }

    results
}
