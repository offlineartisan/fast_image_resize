use fast_image_resize_gedk::dsp::{
    FilterType, resize_f32x1, resize_u8x1, resize_u8x4, resize_u16x1,
};
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

fn oracle_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../oracle")
        .join(rel)
}

fn read_bytes(rel: &str) -> Vec<u8> {
    fs::read(oracle_path(rel)).expect("read oracle")
}

fn bytes_to_u16(b: &[u8]) -> Vec<u16> {
    b.chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect()
}

fn bytes_to_f32(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn bench_us<F: FnMut()>(warmup: usize, trials: usize, iters: usize, mut f: F) -> (f64, f64) {
    for _ in 0..warmup {
        f();
    }
    let mut samples = Vec::with_capacity(trials);
    for _ in 0..trials {
        let t0 = Instant::now();
        for _ in 0..iters {
            f();
        }
        samples.push(t0.elapsed().as_secs_f64() * 1e6 / iters as f64);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = samples[samples.len() / 2];
    let p95_idx = ((samples.len() - 1) * 95) / 100;
    let p95 = samples[p95_idx];
    (med, p95)
}

fn main() {
    let rgba256 = read_bytes("inputs/rgba_256x192.bin");
    let rgba64 = read_bytes("inputs/rgba_64x48.bin");
    let gray_u8 = read_bytes("inputs/gray_u8_256x192.bin");
    let gray_u16 = bytes_to_u16(&read_bytes("inputs/gray_u16_192x128.bin"));
    let gray_f32 = bytes_to_f32(&read_bytes("inputs/gray_f32_192x128.bin"));

    let mut dst_rgba_down = vec![0u8; 113 * 85 * 4];
    let mut dst_rgba_up = vec![0u8; 150 * 110 * 4];
    let mut dst_u8 = vec![0u8; 96 * 72];
    let mut dst_u16 = vec![0u16; 80 * 60];
    let mut dst_f32 = vec![0.0f32; 80 * 60];

    let (m_rgba_down, p_rgba_down) = bench_us(5, 11, 20, || {
        resize_u8x4(
            black_box(&rgba256),
            256,
            192,
            &mut dst_rgba_down,
            113,
            85,
            FilterType::Lanczos3,
        );
        black_box(&dst_rgba_down);
    });
    let (m_rgba_up, p_rgba_up) = bench_us(5, 11, 20, || {
        resize_u8x4(
            black_box(&rgba64),
            64,
            48,
            &mut dst_rgba_up,
            150,
            110,
            FilterType::CatmullRom,
        );
        black_box(&dst_rgba_up);
    });
    let (m_u8, p_u8) = bench_us(5, 11, 20, || {
        resize_u8x1(
            black_box(&gray_u8),
            256,
            192,
            &mut dst_u8,
            96,
            72,
            FilterType::Lanczos3,
        );
        black_box(&dst_u8);
    });
    let (m_u16, p_u16) = bench_us(5, 11, 20, || {
        resize_u16x1(
            black_box(&gray_u16),
            192,
            128,
            &mut dst_u16,
            80,
            60,
            FilterType::CatmullRom,
        );
        black_box(&dst_u16);
    });
    let (m_f32, p_f32) = bench_us(5, 11, 20, || {
        resize_f32x1(
            black_box(&gray_f32),
            192,
            128,
            &mut dst_f32,
            80,
            60,
            FilterType::Lanczos3,
        );
        black_box(&dst_f32);
    });
    let sum_med = m_rgba_down + m_rgba_up + m_u8 + m_u16 + m_f32;
    let sum_p95 = p_rgba_down + p_rgba_up + p_u8 + p_u16 + p_f32;
    println!("rgba_down_lanczos3: median={m_rgba_down:.2} us p95={p_rgba_down:.2} us");
    println!("rgba_up_catmull:    median={m_rgba_up:.2} us p95={p_rgba_up:.2} us");
    println!("gray_u8_lanczos3:   median={m_u8:.2} us p95={p_u8:.2} us");
    println!("gray_u16_catmull:   median={m_u16:.2} us p95={p_u16:.2} us");
    println!("gray_f32_lanczos3:  median={m_f32:.2} us p95={p_f32:.2} us");
    println!("end_to_end_sum:     median={sum_med:.2} us p95={sum_p95:.2} us");
}
