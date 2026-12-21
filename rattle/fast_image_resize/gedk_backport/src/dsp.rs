use core::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterType {
    Box,
    Bilinear,
    Hamming,
    CatmullRom,
    Mitchell,
    Gaussian,
    Lanczos3,
}

#[derive(Debug, Clone, Copy)]
pub struct Bound {
    pub start: u32,
    pub size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Coefficients {
    pub values: Vec<f64>,
    pub window_size: usize,
    pub bounds: Vec<Bound>,
    pub min_bound_start: u32,
    pub max_bound_end: u32,
}

#[derive(Debug, Clone)]
pub struct FlatPlanI16 {
    pub precision: u8,
    pub starts: Vec<u32>,
    pub offsets: Vec<u32>,
    pub sizes: Vec<u32>,
    pub weights: Vec<i16>,
}

#[derive(Debug, Clone)]
pub struct FlatPlanI32 {
    pub precision: u8,
    pub starts: Vec<u32>,
    pub offsets: Vec<u32>,
    pub sizes: Vec<u32>,
    pub weights: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct FlatPlanF64 {
    pub starts: Vec<u32>,
    pub offsets: Vec<u32>,
    pub sizes: Vec<u32>,
    pub weights: Vec<f64>,
}

const PRECISION_BITS_U8: u8 = 32 - 8 - 2;
const MAX_COEFFS_PRECISION_U8: u8 = 16 - 1;

const PRECISION_BITS_U16: u8 = 64 - 16 - 2;
const MAX_COEFFS_PRECISION_U16: u8 = 32 - 1;

#[inline]
fn box_filter(x: f64) -> f64 {
    if x > -0.5 && x <= 0.5 { 1.0 } else { 0.0 }
}

#[inline]
fn bilinear_filter(mut x: f64) -> f64 {
    x = x.abs();
    if x < 1.0 { 1.0 - x } else { 0.0 }
}

#[inline]
fn hamming_filter(mut x: f64) -> f64 {
    x = x.abs();
    if x == 0.0 {
        1.0
    } else if x >= 1.0 {
        0.0
    } else {
        x *= PI;
        (0.54 + 0.46 * x.cos()) * x.sin() / x
    }
}

#[inline]
fn catmul_filter(mut x: f64) -> f64 {
    const A: f64 = -0.5;
    x = x.abs();
    if x < 1.0 {
        ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0
    } else if x < 2.0 {
        (((x - 5.0) * x + 8.0) * x - 4.0) * A
    } else {
        0.0
    }
}

#[inline]
fn mitchell_filter(mut x: f64) -> f64 {
    x = x.abs();
    if x < 1.0 {
        (7.0 * x / 6.0 - 2.0) * x * x + 16.0 / 18.0
    } else if x < 2.0 {
        ((2.0 - 7.0 * x / 18.0) * x - 10.0 / 3.0) * x + 16.0 / 9.0
    } else {
        0.0
    }
}

#[inline]
fn gaussian_filter(x: f64) -> f64 {
    if (-3.0..3.0).contains(&x) {
        let r = 0.5f64;
        ((2.0 * PI).sqrt() * r).recip() * (-x.powi(2) / (2.0 * r.powi(2))).exp()
    } else {
        0.0
    }
}

#[inline]
fn sinc_filter(mut x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        x *= PI;
        x.sin() / x
    }
}

#[inline]
fn lanczos_filter(x: f64) -> f64 {
    if (-3.0..3.0).contains(&x) {
        sinc_filter(x) * sinc_filter(x / 3.0)
    } else {
        0.0
    }
}

#[inline]
pub fn get_filter_func(filter_type: FilterType) -> (fn(f64) -> f64, f64) {
    match filter_type {
        FilterType::Box => (box_filter, 0.5),
        FilterType::Bilinear => (bilinear_filter, 1.0),
        FilterType::Hamming => (hamming_filter, 1.0),
        FilterType::CatmullRom => (catmul_filter, 2.0),
        FilterType::Mitchell => (mitchell_filter, 2.0),
        FilterType::Gaussian => (gaussian_filter, 3.0),
        FilterType::Lanczos3 => (lanczos_filter, 3.0),
    }
}

pub fn precompute_coefficients(
    in_size: u32,
    in0: f64,
    in1: f64,
    out_size: u32,
    filter_type: FilterType,
    adaptive_kernel_size: bool,
) -> Coefficients {
    if in_size == 0 || out_size == 0 {
        return Coefficients::default();
    }
    let scale = (in1 - in0) / out_size as f64;
    if scale <= 0.0 {
        return Coefficients::default();
    }
    let (filter, filter_support) = get_filter_func(filter_type);
    let filter_scale = if adaptive_kernel_size {
        scale.max(1.0)
    } else {
        1.0
    };
    let filter_radius = filter_support * filter_scale;
    let window_size = filter_radius.ceil() as usize * 2 + 1;
    let recip_filter_scale = 1.0 / filter_scale;

    let mut coeffs: Vec<f64> = Vec::with_capacity(window_size * out_size as usize);
    let mut bounds: Vec<Bound> = Vec::with_capacity(out_size as usize);
    let mut min_bound_start = u32::MAX;
    let mut max_bound_end = 0u32;

    for out_x in 0..out_size {
        let in_center = in0 + (out_x as f64 + 0.5) * scale;
        let x_min = (in_center - filter_radius).floor().max(0.0) as u32;
        let x_max = (in_center + filter_radius).ceil().min(in_size as f64) as u32;

        let cur_index = coeffs.len();
        let mut ww = 0.0f64;
        let center = in_center - 0.5;
        let mut bound_start = x_min;
        let mut bound_end = x_max;

        for x in x_min..x_max {
            let w = filter((x as f64 - center) * recip_filter_scale);
            if x == bound_start && w == 0.0 {
                bound_start += 1;
            } else {
                coeffs.push(w);
                ww += w;
            }
        }
        for &c in coeffs.iter().rev() {
            if bound_end <= bound_start || c != 0.0 {
                break;
            }
            bound_end -= 1;
        }
        if ww != 0.0 {
            for w in &mut coeffs[cur_index..] {
                *w /= ww;
            }
        }
        coeffs.resize(cur_index + window_size, 0.0);
        bounds.push(Bound {
            start: bound_start,
            size: bound_end - bound_start,
        });
        min_bound_start = min_bound_start.min(bound_start);
        max_bound_end = max_bound_end.max(bound_end);
    }

    if bounds.is_empty() {
        min_bound_start = 0;
    }

    Coefficients {
        values: coeffs,
        window_size,
        bounds,
        min_bound_start,
        max_bound_end,
    }
}

pub fn build_plan_i16(coeffs: &Coefficients) -> FlatPlanI16 {
    let max_weight = coeffs
        .values
        .iter()
        .max_by(|&x, &y| x.partial_cmp(y).unwrap())
        .copied()
        .unwrap_or(0.0);

    let mut precision = 0u8;
    for cur_precision in 0..PRECISION_BITS_U8 {
        precision = cur_precision;
        let next_value: i32 = (max_weight * (1 << (precision + 1)) as f64).round() as i32;
        if next_value >= (1 << MAX_COEFFS_PRECISION_U8) {
            break;
        }
    }

    let n = coeffs.bounds.len();
    let mut starts = Vec::with_capacity(n);
    let mut offsets = Vec::with_capacity(n);
    let mut sizes = Vec::with_capacity(n);
    let mut weights = Vec::new();

    if coeffs.window_size > 0 {
        let scale = (1 << precision) as f64;
        for (chunk, bound) in coeffs
            .values
            .chunks_exact(coeffs.window_size)
            .zip(&coeffs.bounds)
        {
            starts.push(bound.start);
            offsets.push(weights.len() as u32);
            sizes.push(bound.size);
            for &v in chunk.iter().take(bound.size as usize) {
                weights.push((v * scale).round() as i16);
            }
        }
    }

    FlatPlanI16 {
        precision,
        starts,
        offsets,
        sizes,
        weights,
    }
}

pub fn build_plan_i32(coeffs: &Coefficients) -> FlatPlanI32 {
    let max_weight = coeffs
        .values
        .iter()
        .max_by(|&x, &y| x.partial_cmp(y).unwrap())
        .copied()
        .unwrap_or(0.0);

    let mut precision = 0u8;
    for cur_precision in 0..PRECISION_BITS_U16 {
        precision = cur_precision;
        let next_value: i64 = (max_weight * (1i64 << (precision + 1)) as f64).round() as i64;
        if next_value >= (1i64 << MAX_COEFFS_PRECISION_U16) {
            break;
        }
    }

    let n = coeffs.bounds.len();
    let mut starts = Vec::with_capacity(n);
    let mut offsets = Vec::with_capacity(n);
    let mut sizes = Vec::with_capacity(n);
    let mut weights = Vec::new();

    if coeffs.window_size > 0 {
        let scale = (1i64 << precision) as f64;
        for (chunk, bound) in coeffs
            .values
            .chunks_exact(coeffs.window_size)
            .zip(&coeffs.bounds)
        {
            starts.push(bound.start);
            offsets.push(weights.len() as u32);
            sizes.push(bound.size);
            for &v in chunk.iter().take(bound.size as usize) {
                weights.push((v * scale).round() as i32);
            }
        }
    }

    FlatPlanI32 {
        precision,
        starts,
        offsets,
        sizes,
        weights,
    }
}

pub fn build_plan_f64(coeffs: &Coefficients) -> FlatPlanF64 {
    let n = coeffs.bounds.len();
    let mut starts = Vec::with_capacity(n);
    let mut offsets = Vec::with_capacity(n);
    let mut sizes = Vec::with_capacity(n);
    let mut weights = Vec::new();

    if coeffs.window_size > 0 {
        for (chunk, bound) in coeffs
            .values
            .chunks_exact(coeffs.window_size)
            .zip(&coeffs.bounds)
        {
            starts.push(bound.start);
            offsets.push(weights.len() as u32);
            sizes.push(bound.size);
            weights.extend_from_slice(&chunk[..bound.size as usize]);
        }
    }

    FlatPlanF64 {
        starts,
        offsets,
        sizes,
        weights,
    }
}

#[inline(always)]
fn clip_u8(v: i32, precision: u8) -> u8 {
    let shifted = v >> precision;
    if shifted <= 0 {
        0
    } else if shifted >= 255 {
        255
    } else {
        shifted as u8
    }
}

#[inline(always)]
fn clip_u16(v: i64, precision: u8) -> u16 {
    let shifted = v >> precision;
    if shifted <= 0 {
        0
    } else if shifted >= 65535 {
        65535
    } else {
        shifted as u16
    }
}

/// Vertical convolution over flat u8 byte rows (works for U8 with stride=w*1 and U8x4 with stride=w*4).
pub fn vert_conv_u8(
    src: &[u8],
    src_row_bytes: usize,
    x_byte_offset: usize,
    dst: &mut [u8],
    dst_row_bytes: usize,
    dst_height: usize,
    plan: &FlatPlanI16,
) {
    if crate::rattle_bridge::try_vert_conv_u8(
        src,
        src_row_bytes,
        x_byte_offset,
        dst,
        dst_row_bytes,
        dst_height,
        plan,
    ) {
        return;
    }
    let precision = plan.precision;
    let initial = 1i32 << (precision - 1);
    for dy in 0..dst_height {
        let first_y = plan.starts[dy] as usize;
        let off = plan.offsets[dy] as usize;
        let sz = plan.sizes[dy] as usize;
        let ks = &plan.weights[off..off + sz];
        let dst_row = &mut dst[dy * dst_row_bytes..(dy + 1) * dst_row_bytes];

        let mut x = 0usize;
        while x + 32 <= dst_row_bytes {
            let mut acc = [initial; 32];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i32;
                let base = (first_y + i) * src_row_bytes + x_byte_offset + x;
                let s_chunk = &src[base..base + 32];
                for lane in 0..32 {
                    acc[lane] = acc[lane].wrapping_add((s_chunk[lane] as i32).wrapping_mul(ki));
                }
            }
            let d_chunk = &mut dst_row[x..x + 32];
            for lane in 0..32 {
                d_chunk[lane] = clip_u8(acc[lane], precision);
            }
            x += 32;
        }
        while x + 8 <= dst_row_bytes {
            let mut acc = [initial; 8];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i32;
                let base = (first_y + i) * src_row_bytes + x_byte_offset + x;
                let s_chunk = &src[base..base + 8];
                for lane in 0..8 {
                    acc[lane] = acc[lane].wrapping_add((s_chunk[lane] as i32).wrapping_mul(ki));
                }
            }
            let d_chunk = &mut dst_row[x..x + 8];
            for lane in 0..8 {
                d_chunk[lane] = clip_u8(acc[lane], precision);
            }
            x += 8;
        }
        while x < dst_row_bytes {
            let mut acc = initial;
            for (i, &k) in ks.iter().enumerate() {
                let sy = first_y + i;
                let s = src[sy * src_row_bytes + x_byte_offset + x] as i32;
                acc = acc.wrapping_add(s.wrapping_mul(k as i32));
            }
            dst_row[x] = clip_u8(acc, precision);
            x += 1;
        }
    }
}

/// Horizontal convolution for U8x4 (4 channels interleaved).
pub fn horiz_conv_u8x4(
    src: &[u8],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u8],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI16,
) {
    if crate::rattle_bridge::try_horiz_conv_u8x4(
        src,
        src_width,
        src_y_offset,
        dst,
        dst_width,
        height,
        plan,
    ) {
        return;
    }
    let precision = plan.precision;
    let initial = 1i32 << (precision - 1);
    let src_stride = src_width * 4;
    let dst_stride = dst_width * 4;

    let mut y = 0usize;
    while y + 4 <= height {
        let sbase = (src_y_offset + y) * src_stride;
        let sr0 = &src[sbase..sbase + src_stride];
        let sr1 = &src[sbase + src_stride..sbase + 2 * src_stride];
        let sr2 = &src[sbase + 2 * src_stride..sbase + 3 * src_stride];
        let sr3 = &src[sbase + 3 * src_stride..sbase + 4 * src_stride];

        let dbase = y * dst_stride;
        let (dr0, rest) = dst[dbase..dbase + 4 * dst_stride].split_at_mut(dst_stride);
        let (dr1, rest) = rest.split_at_mut(dst_stride);
        let (dr2, dr3) = rest.split_at_mut(dst_stride);

        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let p_start = first_x * 4;
            let p_end = (first_x + sz) * 4;
            let w0 = &sr0[p_start..p_end];
            let w1 = &sr1[p_start..p_end];
            let w2 = &sr2[p_start..p_end];
            let w3 = &sr3[p_start..p_end];

            let mut a0 = [initial; 4];
            let mut a1 = [initial; 4];
            let mut a2 = [initial; 4];
            let mut a3 = [initial; 4];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i32;
                let q = i * 4;
                let p0 = &w0[q..q + 4];
                let p1 = &w1[q..q + 4];
                let p2 = &w2[q..q + 4];
                let p3 = &w3[q..q + 4];
                for c in 0..4 {
                    a0[c] = a0[c].wrapping_add((p0[c] as i32).wrapping_mul(ki));
                    a1[c] = a1[c].wrapping_add((p1[c] as i32).wrapping_mul(ki));
                    a2[c] = a2[c].wrapping_add((p2[c] as i32).wrapping_mul(ki));
                    a3[c] = a3[c].wrapping_add((p3[c] as i32).wrapping_mul(ki));
                }
            }
            let dp = dx * 4;
            for c in 0..4 {
                dr0[dp + c] = clip_u8(a0[c], precision);
                dr1[dp + c] = clip_u8(a1[c], precision);
                dr2[dp + c] = clip_u8(a2[c], precision);
                dr3[dp + c] = clip_u8(a3[c], precision);
            }
        }
        y += 4;
    }

    while y < height {
        let src_row = &src[(src_y_offset + y) * src_stride..(src_y_offset + y + 1) * src_stride];
        let dst_row = &mut dst[y * dst_stride..(y + 1) * dst_stride];
        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &src_row[first_x * 4..(first_x + sz) * 4];
            let mut a0 = [initial; 4];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i32;
                let p = &w0[i * 4..i * 4 + 4];
                for c in 0..4 {
                    a0[c] = a0[c].wrapping_add((p[c] as i32).wrapping_mul(ki));
                }
            }
            let dp = dx * 4;
            for c in 0..4 {
                dst_row[dp + c] = clip_u8(a0[c], precision);
            }
        }
        y += 1;
    }
}

/// Horizontal convolution for U8 (1 channel).
pub fn horiz_conv_u8x1(
    src: &[u8],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u8],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI16,
) {
    if crate::rattle_bridge::try_horiz_conv_u8x1(
        src,
        src_width,
        src_y_offset,
        dst,
        dst_width,
        height,
        plan,
    ) {
        return;
    }
    let precision = plan.precision;
    let initial = 1i32 << (precision - 1);
    let mut y = 0usize;
    while y + 4 <= height {
        let sbase = (src_y_offset + y) * src_width;
        let sr0 = &src[sbase..sbase + src_width];
        let sr1 = &src[sbase + src_width..sbase + 2 * src_width];
        let sr2 = &src[sbase + 2 * src_width..sbase + 3 * src_width];
        let sr3 = &src[sbase + 3 * src_width..sbase + 4 * src_width];

        let dbase = y * dst_width;
        let (dr0, rest) = dst[dbase..dbase + 4 * dst_width].split_at_mut(dst_width);
        let (dr1, rest) = rest.split_at_mut(dst_width);
        let (dr2, dr3) = rest.split_at_mut(dst_width);

        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &sr0[first_x..first_x + sz];
            let w1 = &sr1[first_x..first_x + sz];
            let w2 = &sr2[first_x..first_x + sz];
            let w3 = &sr3[first_x..first_x + sz];

            let mut a0 = [0i32; 8];
            let mut a1 = [0i32; 8];
            let mut a2 = [0i32; 8];
            let mut a3 = [0i32; 8];
            let mut i = 0usize;
            while i + 8 <= sz {
                let kc = &ks[i..i + 8];
                let c0 = &w0[i..i + 8];
                let c1 = &w1[i..i + 8];
                let c2 = &w2[i..i + 8];
                let c3 = &w3[i..i + 8];
                for lane in 0..8 {
                    let ki = kc[lane] as i32;
                    a0[lane] = a0[lane].wrapping_add((c0[lane] as i32).wrapping_mul(ki));
                    a1[lane] = a1[lane].wrapping_add((c1[lane] as i32).wrapping_mul(ki));
                    a2[lane] = a2[lane].wrapping_add((c2[lane] as i32).wrapping_mul(ki));
                    a3[lane] = a3[lane].wrapping_add((c3[lane] as i32).wrapping_mul(ki));
                }
                i += 8;
            }
            let mut s0 = initial
                .wrapping_add(a0[0])
                .wrapping_add(a0[1])
                .wrapping_add(a0[2])
                .wrapping_add(a0[3])
                .wrapping_add(a0[4])
                .wrapping_add(a0[5])
                .wrapping_add(a0[6])
                .wrapping_add(a0[7]);
            let mut s1 = initial
                .wrapping_add(a1[0])
                .wrapping_add(a1[1])
                .wrapping_add(a1[2])
                .wrapping_add(a1[3])
                .wrapping_add(a1[4])
                .wrapping_add(a1[5])
                .wrapping_add(a1[6])
                .wrapping_add(a1[7]);
            let mut s2 = initial
                .wrapping_add(a2[0])
                .wrapping_add(a2[1])
                .wrapping_add(a2[2])
                .wrapping_add(a2[3])
                .wrapping_add(a2[4])
                .wrapping_add(a2[5])
                .wrapping_add(a2[6])
                .wrapping_add(a2[7]);
            let mut s3 = initial
                .wrapping_add(a3[0])
                .wrapping_add(a3[1])
                .wrapping_add(a3[2])
                .wrapping_add(a3[3])
                .wrapping_add(a3[4])
                .wrapping_add(a3[5])
                .wrapping_add(a3[6])
                .wrapping_add(a3[7]);
            while i < sz {
                let ki = ks[i] as i32;
                s0 = s0.wrapping_add((w0[i] as i32).wrapping_mul(ki));
                s1 = s1.wrapping_add((w1[i] as i32).wrapping_mul(ki));
                s2 = s2.wrapping_add((w2[i] as i32).wrapping_mul(ki));
                s3 = s3.wrapping_add((w3[i] as i32).wrapping_mul(ki));
                i += 1;
            }
            dr0[dx] = clip_u8(s0, precision);
            dr1[dx] = clip_u8(s1, precision);
            dr2[dx] = clip_u8(s2, precision);
            dr3[dx] = clip_u8(s3, precision);
        }
        y += 4;
    }

    while y < height {
        let src_row = &src[(src_y_offset + y) * src_width..(src_y_offset + y + 1) * src_width];
        let dst_row = &mut dst[y * dst_width..(y + 1) * dst_width];
        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &src_row[first_x..first_x + sz];
            let mut acc = initial;
            for (i, &k) in ks.iter().enumerate() {
                acc = acc.wrapping_add((w0[i] as i32).wrapping_mul(k as i32));
            }
            dst_row[dx] = clip_u8(acc, precision);
        }
        y += 1;
    }
}

/// Horizontal convolution for U16 (1 channel).
pub fn horiz_conv_u16x1(
    src: &[u16],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u16],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI32,
) {
    if crate::rattle_bridge::try_horiz_conv_u16x1(
        src,
        src_width,
        src_y_offset,
        dst,
        dst_width,
        height,
        plan,
    ) {
        return;
    }
    let precision = plan.precision;
    let initial = 1i64 << (precision - 1);
    let mut y = 0usize;
    while y + 4 <= height {
        let sbase = (src_y_offset + y) * src_width;
        let sr0 = &src[sbase..sbase + src_width];
        let sr1 = &src[sbase + src_width..sbase + 2 * src_width];
        let sr2 = &src[sbase + 2 * src_width..sbase + 3 * src_width];
        let sr3 = &src[sbase + 3 * src_width..sbase + 4 * src_width];

        let dbase = y * dst_width;
        let (dr0, rest) = dst[dbase..dbase + 4 * dst_width].split_at_mut(dst_width);
        let (dr1, rest) = rest.split_at_mut(dst_width);
        let (dr2, dr3) = rest.split_at_mut(dst_width);

        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &sr0[first_x..first_x + sz];
            let w1 = &sr1[first_x..first_x + sz];
            let w2 = &sr2[first_x..first_x + sz];
            let w3 = &sr3[first_x..first_x + sz];

            let mut a0 = [0i64; 4];
            let mut a1 = [0i64; 4];
            let mut a2 = [0i64; 4];
            let mut a3 = [0i64; 4];
            let mut i = 0usize;
            while i + 4 <= sz {
                let kc = &ks[i..i + 4];
                let c0 = &w0[i..i + 4];
                let c1 = &w1[i..i + 4];
                let c2 = &w2[i..i + 4];
                let c3 = &w3[i..i + 4];
                for lane in 0..4 {
                    let ki = kc[lane] as i64;
                    a0[lane] = a0[lane].wrapping_add((c0[lane] as i64).wrapping_mul(ki));
                    a1[lane] = a1[lane].wrapping_add((c1[lane] as i64).wrapping_mul(ki));
                    a2[lane] = a2[lane].wrapping_add((c2[lane] as i64).wrapping_mul(ki));
                    a3[lane] = a3[lane].wrapping_add((c3[lane] as i64).wrapping_mul(ki));
                }
                i += 4;
            }
            let mut s0 = initial
                .wrapping_add(a0[0])
                .wrapping_add(a0[1])
                .wrapping_add(a0[2])
                .wrapping_add(a0[3]);
            let mut s1 = initial
                .wrapping_add(a1[0])
                .wrapping_add(a1[1])
                .wrapping_add(a1[2])
                .wrapping_add(a1[3]);
            let mut s2 = initial
                .wrapping_add(a2[0])
                .wrapping_add(a2[1])
                .wrapping_add(a2[2])
                .wrapping_add(a2[3]);
            let mut s3 = initial
                .wrapping_add(a3[0])
                .wrapping_add(a3[1])
                .wrapping_add(a3[2])
                .wrapping_add(a3[3]);
            while i < sz {
                let ki = ks[i] as i64;
                s0 = s0.wrapping_add((w0[i] as i64).wrapping_mul(ki));
                s1 = s1.wrapping_add((w1[i] as i64).wrapping_mul(ki));
                s2 = s2.wrapping_add((w2[i] as i64).wrapping_mul(ki));
                s3 = s3.wrapping_add((w3[i] as i64).wrapping_mul(ki));
                i += 1;
            }
            dr0[dx] = clip_u16(s0, precision);
            dr1[dx] = clip_u16(s1, precision);
            dr2[dx] = clip_u16(s2, precision);
            dr3[dx] = clip_u16(s3, precision);
        }
        y += 4;
    }

    while y < height {
        let src_row = &src[(src_y_offset + y) * src_width..(src_y_offset + y + 1) * src_width];
        let dst_row = &mut dst[y * dst_width..(y + 1) * dst_width];
        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &src_row[first_x..first_x + sz];
            let mut acc = initial;
            for (i, &k) in ks.iter().enumerate() {
                acc = acc.wrapping_add((w0[i] as i64).wrapping_mul(k as i64));
            }
            dst_row[dx] = clip_u16(acc, precision);
        }
        y += 1;
    }
}

/// Vertical convolution for U16 (1 channel).
pub fn vert_conv_u16(
    src: &[u16],
    src_width: usize,
    x_offset: usize,
    dst: &mut [u16],
    dst_width: usize,
    dst_height: usize,
    plan: &FlatPlanI32,
) {
    if crate::rattle_bridge::try_vert_conv_u16(
        src, src_width, x_offset, dst, dst_width, dst_height, plan,
    ) {
        return;
    }
    let precision = plan.precision;
    let initial = 1i64 << (precision - 1);
    for dy in 0..dst_height {
        let first_y = plan.starts[dy] as usize;
        let off = plan.offsets[dy] as usize;
        let sz = plan.sizes[dy] as usize;
        let ks = &plan.weights[off..off + sz];
        let dst_row = &mut dst[dy * dst_width..(dy + 1) * dst_width];

        let mut x = 0usize;
        while x + 16 <= dst_width {
            let mut acc = [initial; 16];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i64;
                let base = (first_y + i) * src_width + x_offset + x;
                let s_chunk = &src[base..base + 16];
                for lane in 0..16 {
                    acc[lane] = acc[lane].wrapping_add((s_chunk[lane] as i64).wrapping_mul(ki));
                }
            }
            let d_chunk = &mut dst_row[x..x + 16];
            for lane in 0..16 {
                d_chunk[lane] = clip_u16(acc[lane], precision);
            }
            x += 16;
        }
        while x + 4 <= dst_width {
            let mut acc = [initial; 4];
            for (i, &k) in ks.iter().enumerate() {
                let ki = k as i64;
                let base = (first_y + i) * src_width + x_offset + x;
                let s_chunk = &src[base..base + 4];
                for lane in 0..4 {
                    acc[lane] = acc[lane].wrapping_add((s_chunk[lane] as i64).wrapping_mul(ki));
                }
            }
            let d_chunk = &mut dst_row[x..x + 4];
            for lane in 0..4 {
                d_chunk[lane] = clip_u16(acc[lane], precision);
            }
            x += 4;
        }
        while x < dst_width {
            let mut acc = initial;
            for (i, &k) in ks.iter().enumerate() {
                let sy = first_y + i;
                acc = acc.wrapping_add(
                    (src[sy * src_width + x_offset + x] as i64).wrapping_mul(k as i64),
                );
            }
            dst_row[x] = clip_u16(acc, precision);
            x += 1;
        }
    }
}

/// Horizontal convolution for F32 (1 channel, f64 non-FMA exact-order accumulation).
pub fn horiz_conv_f32x1(
    src: &[f32],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [f32],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanF64,
) {
    if crate::rattle_bridge::try_horiz_conv_f32x1(
        src,
        src_width,
        src_y_offset,
        dst,
        dst_width,
        height,
        plan,
    ) {
        return;
    }
    let mut y = 0usize;
    while y + 4 <= height {
        let sbase = (src_y_offset + y) * src_width;
        let sr0 = &src[sbase..sbase + src_width];
        let sr1 = &src[sbase + src_width..sbase + 2 * src_width];
        let sr2 = &src[sbase + 2 * src_width..sbase + 3 * src_width];
        let sr3 = &src[sbase + 3 * src_width..sbase + 4 * src_width];

        let dbase = y * dst_width;
        let (dr0, rest) = dst[dbase..dbase + 4 * dst_width].split_at_mut(dst_width);
        let (dr1, rest) = rest.split_at_mut(dst_width);
        let (dr2, dr3) = rest.split_at_mut(dst_width);

        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &sr0[first_x..first_x + sz];
            let w1 = &sr1[first_x..first_x + sz];
            let w2 = &sr2[first_x..first_x + sz];
            let w3 = &sr3[first_x..first_x + sz];

            let mut ss = [0.0f64; 4];
            for (i, &k) in ks.iter().enumerate() {
                ss[0] += (w0[i] as f64) * k;
                ss[1] += (w1[i] as f64) * k;
                ss[2] += (w2[i] as f64) * k;
                ss[3] += (w3[i] as f64) * k;
            }
            dr0[dx] = ss[0] as f32;
            dr1[dx] = ss[1] as f32;
            dr2[dx] = ss[2] as f32;
            dr3[dx] = ss[3] as f32;
        }
        y += 4;
    }

    while y < height {
        let src_row = &src[(src_y_offset + y) * src_width..(src_y_offset + y + 1) * src_width];
        let dst_row = &mut dst[y * dst_width..(y + 1) * dst_width];
        for dx in 0..dst_width {
            let first_x = plan.starts[dx] as usize;
            let off = plan.offsets[dx] as usize;
            let sz = plan.sizes[dx] as usize;
            let ks = &plan.weights[off..off + sz];
            let w0 = &src_row[first_x..first_x + sz];
            let mut ss = 0.0f64;
            for (i, &k) in ks.iter().enumerate() {
                ss += (w0[i] as f64) * k;
            }
            dst_row[dx] = ss as f32;
        }
        y += 1;
    }
}

/// Vertical convolution for F32 (1 channel, f64 non-FMA exact-order accumulation).
pub fn vert_conv_f32(
    src: &[f32],
    src_width: usize,
    x_offset: usize,
    dst: &mut [f32],
    dst_width: usize,
    dst_height: usize,
    plan: &FlatPlanF64,
) {
    if crate::rattle_bridge::try_vert_conv_f32(
        src, src_width, x_offset, dst, dst_width, dst_height, plan,
    ) {
        return;
    }
    for dy in 0..dst_height {
        let first_y = plan.starts[dy] as usize;
        let off = plan.offsets[dy] as usize;
        let sz = plan.sizes[dy] as usize;
        let ks = &plan.weights[off..off + sz];
        let dst_row = &mut dst[dy * dst_width..(dy + 1) * dst_width];

        let mut x = 0usize;
        while x + 8 <= dst_width {
            let mut ss = [0.0f64; 8];
            for (i, &k) in ks.iter().enumerate() {
                let base = (first_y + i) * src_width + x_offset + x;
                let s_chunk = &src[base..base + 8];
                for lane in 0..8 {
                    ss[lane] += (s_chunk[lane] as f64) * k;
                }
            }
            let d_chunk = &mut dst_row[x..x + 8];
            for lane in 0..8 {
                d_chunk[lane] = ss[lane] as f32;
            }
            x += 8;
        }
        while x + 4 <= dst_width {
            let mut ss = [0.0f64; 4];
            for (i, &k) in ks.iter().enumerate() {
                let base = (first_y + i) * src_width + x_offset + x;
                let s_chunk = &src[base..base + 4];
                for lane in 0..4 {
                    ss[lane] += (s_chunk[lane] as f64) * k;
                }
            }
            let d_chunk = &mut dst_row[x..x + 4];
            for lane in 0..4 {
                d_chunk[lane] = ss[lane] as f32;
            }
            x += 4;
        }
        while x < dst_width {
            let mut ss = 0.0f64;
            for (i, &k) in ks.iter().enumerate() {
                let sy = first_y + i;
                ss += (src[sy * src_width + x_offset + x] as f64) * k;
            }
            dst_row[x] = ss as f32;
            x += 1;
        }
    }
}

pub fn resize_u8x4(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    filter: FilterType,
) {
    if src_w == dst_w && src_h == dst_h {
        dst.copy_from_slice(src);
        return;
    }
    let mut hc = precompute_coefficients(src_w, 0.0, src_w as f64, dst_w, filter, true);
    let vc = precompute_coefficients(src_h, 0.0, src_h as f64, dst_h, filter, true);
    let x_first = hc.min_bound_start;
    let temp_w = (hc.max_bound_end - x_first) as usize;
    let v_plan = build_plan_i16(&vc);
    for b in &mut hc.bounds {
        b.start -= x_first;
    }
    let h_plan = build_plan_i16(&hc);

    let mut temp = vec![0u8; temp_w * dst_h as usize * 4];
    vert_conv_u8(
        src,
        src_w as usize * 4,
        x_first as usize * 4,
        &mut temp,
        temp_w * 4,
        dst_h as usize,
        &v_plan,
    );
    horiz_conv_u8x4(
        &temp,
        temp_w,
        0,
        dst,
        dst_w as usize,
        dst_h as usize,
        &h_plan,
    );
}

pub fn resize_u8x1(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    filter: FilterType,
) {
    if src_w == dst_w && src_h == dst_h {
        dst.copy_from_slice(src);
        return;
    }
    let mut hc = precompute_coefficients(src_w, 0.0, src_w as f64, dst_w, filter, true);
    let vc = precompute_coefficients(src_h, 0.0, src_h as f64, dst_h, filter, true);
    let x_first = hc.min_bound_start;
    let temp_w = (hc.max_bound_end - x_first) as usize;
    let v_plan = build_plan_i16(&vc);
    for b in &mut hc.bounds {
        b.start -= x_first;
    }
    let h_plan = build_plan_i16(&hc);

    let mut temp = vec![0u8; temp_w * dst_h as usize];
    vert_conv_u8(
        src,
        src_w as usize,
        x_first as usize,
        &mut temp,
        temp_w,
        dst_h as usize,
        &v_plan,
    );
    horiz_conv_u8x1(
        &temp,
        temp_w,
        0,
        dst,
        dst_w as usize,
        dst_h as usize,
        &h_plan,
    );
}

pub fn resize_u16x1(
    src: &[u16],
    src_w: u32,
    src_h: u32,
    dst: &mut [u16],
    dst_w: u32,
    dst_h: u32,
    filter: FilterType,
) {
    if src_w == dst_w && src_h == dst_h {
        dst.copy_from_slice(src);
        return;
    }
    let hc = precompute_coefficients(src_w, 0.0, src_w as f64, dst_w, filter, true);
    let mut vc = precompute_coefficients(src_h, 0.0, src_h as f64, dst_h, filter, true);
    let y_first = vc.min_bound_start;
    let temp_h = (vc.max_bound_end - y_first) as usize;
    let h_plan = build_plan_i32(&hc);
    for b in &mut vc.bounds {
        b.start -= y_first;
    }
    let v_plan = build_plan_i32(&vc);

    let mut temp = vec![0u16; dst_w as usize * temp_h];
    horiz_conv_u16x1(
        src,
        src_w as usize,
        y_first as usize,
        &mut temp,
        dst_w as usize,
        temp_h,
        &h_plan,
    );
    vert_conv_u16(
        &temp,
        dst_w as usize,
        0,
        dst,
        dst_w as usize,
        dst_h as usize,
        &v_plan,
    );
}

pub fn resize_f32x1(
    src: &[f32],
    src_w: u32,
    src_h: u32,
    dst: &mut [f32],
    dst_w: u32,
    dst_h: u32,
    filter: FilterType,
) {
    if src_w == dst_w && src_h == dst_h {
        dst.copy_from_slice(src);
        return;
    }
    let hc = precompute_coefficients(src_w, 0.0, src_w as f64, dst_w, filter, true);
    let mut vc = precompute_coefficients(src_h, 0.0, src_h as f64, dst_h, filter, true);
    let y_first = vc.min_bound_start;
    let temp_h = (vc.max_bound_end - y_first) as usize;
    let h_plan = build_plan_f64(&hc);
    for b in &mut vc.bounds {
        b.start -= y_first;
    }
    let v_plan = build_plan_f64(&vc);

    let mut temp = vec![0.0f32; dst_w as usize * temp_h];
    horiz_conv_f32x1(
        src,
        src_w as usize,
        y_first as usize,
        &mut temp,
        dst_w as usize,
        temp_h,
        &h_plan,
    );
    vert_conv_f32(
        &temp,
        dst_w as usize,
        0,
        dst,
        dst_w as usize,
        dst_h as usize,
        &v_plan,
    );
}
