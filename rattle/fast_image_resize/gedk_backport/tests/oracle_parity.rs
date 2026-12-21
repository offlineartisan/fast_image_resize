use fast_image_resize_gedk::dsp::{
    FilterType, resize_f32x1, resize_u8x1, resize_u8x4, resize_u16x1,
};
use fast_image_resize_gedk::ui::ResizerView;
use std::fs;
use std::path::PathBuf;

fn oracle_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../oracle")
        .join(rel)
}

fn read_bytes(rel: &str) -> Vec<u8> {
    fs::read(oracle_path(rel)).expect("read oracle fixture")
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

fn ulp_diff_f32(a: f32, b: f32) -> u32 {
    if a == b {
        return 0;
    }
    let ua = a.to_bits() as i32;
    let ub = b.to_bits() as i32;
    let oa = if ua < 0 { i32::MIN - ua } else { ua };
    let ob = if ub < 0 { i32::MIN - ub } else { ub };
    oa.wrapping_sub(ob).unsigned_abs()
}

#[test]
fn test_gedk_ui_anchor() {
    let view = ResizerView::new((256, 192), (113, 85));
    assert!(view.title.contains("256x192"));
}

#[test]
fn test_u8x4_and_u8x1_exact_parity() {
    // 1. RGBA 256x192 -> 113x85 Lanczos3
    let src = read_bytes("inputs/rgba_256x192.bin");
    let gold = read_bytes("golden/rgba_256x192_to_113x85_lanczos3.bin");
    let mut dst = vec![0u8; gold.len()];
    resize_u8x4(&src, 256, 192, &mut dst, 113, 85, FilterType::Lanczos3);
    assert_eq!(dst, gold, "rgba_256x192_to_113x85_lanczos3 mismatch");

    // 2. RGBA 64x48 -> 150x110 CatmullRom
    let src = read_bytes("inputs/rgba_64x48.bin");
    let gold = read_bytes("golden/rgba_64x48_to_150x110_catmull.bin");
    let mut dst = vec![0u8; gold.len()];
    resize_u8x4(&src, 64, 48, &mut dst, 150, 110, FilterType::CatmullRom);
    assert_eq!(dst, gold, "rgba_64x48_to_150x110_catmull mismatch");

    // 3. RGBA 128x96 -> 64x48 Bilinear
    let src = read_bytes("inputs/rgba_128x96.bin");
    let gold = read_bytes("golden/rgba_128x96_to_64x48_bilinear.bin");
    let mut dst = vec![0u8; gold.len()];
    resize_u8x4(&src, 128, 96, &mut dst, 64, 48, FilterType::Bilinear);
    assert_eq!(dst, gold, "rgba_128x96_to_64x48_bilinear mismatch");

    // 4. Gray U8 256x192 -> 96x72 Lanczos3
    let src = read_bytes("inputs/gray_u8_256x192.bin");
    let gold = read_bytes("golden/gray_u8_256x192_to_96x72_lanczos3.bin");
    let mut dst = vec![0u8; gold.len()];
    resize_u8x1(&src, 256, 192, &mut dst, 96, 72, FilterType::Lanczos3);
    assert_eq!(dst, gold, "gray_u8_256x192_to_96x72_lanczos3 mismatch");

    // 5. Edge cases (zero, 255, impulse)
    let src_zero = vec![0u8; 32 * 32 * 4];
    let gold_zero = read_bytes("golden/edge_zero_19x17.bin");
    let mut dst = vec![0u8; gold_zero.len()];
    resize_u8x4(&src_zero, 32, 32, &mut dst, 19, 17, FilterType::Lanczos3);
    assert_eq!(dst, gold_zero, "edge_zero mismatch");

    let src_max = vec![255u8; 32 * 32 * 4];
    let gold_max = read_bytes("golden/edge_max_19x17.bin");
    resize_u8x4(&src_max, 32, 32, &mut dst, 19, 17, FilterType::Lanczos3);
    assert_eq!(dst, gold_max, "edge_max mismatch");

    let src_imp = read_bytes("inputs/edge_imp_32x32.bin");
    let gold_imp = read_bytes("golden/edge_imp_19x17_lanczos3.bin");
    resize_u8x4(&src_imp, 32, 32, &mut dst, 19, 17, FilterType::Lanczos3);
    assert_eq!(dst, gold_imp, "edge_imp mismatch");
}

#[test]
fn test_u16_exact_parity() {
    let src = bytes_to_u16(&read_bytes("inputs/gray_u16_192x128.bin"));
    let gold = bytes_to_u16(&read_bytes("golden/gray_u16_192x128_to_80x60_catmull.bin"));
    let mut dst = vec![0u16; gold.len()];
    resize_u16x1(&src, 192, 128, &mut dst, 80, 60, FilterType::CatmullRom);
    assert_eq!(dst, gold, "gray_u16_192x128_to_80x60_catmull mismatch");
}

#[test]
fn test_f32_exact_parity() {
    let src = bytes_to_f32(&read_bytes("inputs/gray_f32_192x128.bin"));
    let gold = bytes_to_f32(&read_bytes("golden/gray_f32_192x128_to_80x60_lanczos3.bin"));
    let mut dst = vec![0.0f32; gold.len()];
    resize_f32x1(&src, 192, 128, &mut dst, 80, 60, FilterType::Lanczos3);

    let mut max_abs = 0.0f32;
    let mut max_ulp = 0u32;
    for (i, (&g, &o)) in gold.iter().zip(dst.iter()).enumerate() {
        assert!(o.is_finite(), "non-finite at {i}: {o}");
        max_abs = max_abs.max((g - o).abs());
        max_ulp = max_ulp.max(ulp_diff_f32(g, o));
        assert_eq!(
            o.to_bits(),
            g.to_bits(),
            "f32 bit mismatch at {i}: got {o} ({:#010x}) vs gold {g} ({:#010x})",
            o.to_bits(),
            g.to_bits()
        );
    }
    assert_eq!(max_ulp, 0);
    assert_eq!(max_abs, 0.0);
}
