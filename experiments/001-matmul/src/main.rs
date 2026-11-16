use tensor::Matrix;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n = 720;

    let a = Matrix::from_vec(n, n, vec![1.0; n * n]).unwrap();
    let b = Matrix::from_vec(n, n, vec![0.5; n * n]).unwrap();

    // Untimed warm-up.
    black_box(
        black_box(&a).matmul(black_box(&b)).unwrap()
    );

    let start = Instant::now();

    let result = black_box(&a)
        .matmul(black_box(&b))
        .unwrap();

    black_box(&result);
    let elapsed = start.elapsed();

    println!(
        "{n} × {n}: {:.3} ms",
        elapsed.as_secs_f64() * 1_000.0
    );
}
