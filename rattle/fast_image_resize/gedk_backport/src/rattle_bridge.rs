//! C ABI bridge to proved `Cykooz/fast_image_resize` Rattle kernels (`libfast_image_resize_rattle.so`).
//! All slice arguments are passed as explicit `(ptr, len)` pairs matching Rattle's C ABI.

use crate::dsp::{FlatPlanF64, FlatPlanI16, FlatPlanI32};

#[cfg(feature = "rattle")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RattleMode {
    Rust,
    Base,
    Opt,
    All,
}

#[cfg(feature = "rattle")]
#[inline]
pub fn mode() -> RattleMode {
    static MODE: OnceLock<RattleMode> = OnceLock::new();
    *MODE.get_or_init(
        || match std::env::var("FAST_IMAGE_RESIZE_RATTLE").as_deref() {
            Ok("rust") => RattleMode::Rust,
            Ok("base") => RattleMode::Base,
            Ok("opt") => RattleMode::Opt,
            Ok("all") | Err(_) => RattleMode::All,
            _ => RattleMode::All,
        },
    )
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn mode() -> RattleMode {
    RattleMode::Rust
}

#[cfg(feature = "rattle")]
#[inline]
fn valid_plan_1d(
    starts: &[u32],
    offsets: &[u32],
    sizes: &[u32],
    weights_len: usize,
    src_limit: usize,
    n: usize,
) -> bool {
    if n > starts.len() || n > offsets.len() || n > sizes.len() {
        return false;
    }
    for j in 0..n {
        let st = starts[j] as usize;
        let off = offsets[j] as usize;
        let sz = sizes[j] as usize;
        if st.saturating_add(sz) > src_limit || off.saturating_add(sz) > weights_len {
            return false;
        }
    }
    true
}

#[cfg(feature = "rattle")]
#[allow(clippy::too_many_arguments)]
unsafe extern "C" {
    fn fir_rattle_vert_conv_u8_base(
        src_ptr: *const u8,
        src_len: usize,
        src_row_bytes: usize,
        src_height: usize,
        x_byte_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_row_bytes: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_vert_conv_u8_opt(
        src_ptr: *const u8,
        src_len: usize,
        src_row_bytes: usize,
        src_height: usize,
        x_byte_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_row_bytes: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u8x4_base(
        src_ptr: *const u8,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u8x4_opt(
        src_ptr: *const u8,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u8x1_base(
        src_ptr: *const u8,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u8x1_opt(
        src_ptr: *const u8,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u8,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i16,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u16x1_base(
        src_ptr: *const u16,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u16,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i32,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_u16x1_opt(
        src_ptr: *const u16,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut u16,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i32,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_vert_conv_u16_base(
        src_ptr: *const u16,
        src_len: usize,
        src_width: usize,
        src_height: usize,
        x_offset: usize,
        dst_ptr: *mut u16,
        dst_len: usize,
        dst_width: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i32,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_vert_conv_u16_opt(
        src_ptr: *const u16,
        src_len: usize,
        src_width: usize,
        src_height: usize,
        x_offset: usize,
        dst_ptr: *mut u16,
        dst_len: usize,
        dst_width: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const i32,
        weights_len: usize,
        precision: u8,
    );
    fn fir_rattle_horiz_conv_f32x1_base(
        src_ptr: *const f32,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut f32,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const f64,
        weights_len: usize,
    );
    fn fir_rattle_horiz_conv_f32x1_opt(
        src_ptr: *const f32,
        src_len: usize,
        src_width: usize,
        src_y_offset: usize,
        dst_ptr: *mut f32,
        dst_len: usize,
        dst_width: usize,
        height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const f64,
        weights_len: usize,
    );
    fn fir_rattle_vert_conv_f32_base(
        src_ptr: *const f32,
        src_len: usize,
        src_width: usize,
        src_height: usize,
        x_offset: usize,
        dst_ptr: *mut f32,
        dst_len: usize,
        dst_width: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const f64,
        weights_len: usize,
    );
    fn fir_rattle_vert_conv_f32_opt(
        src_ptr: *const f32,
        src_len: usize,
        src_width: usize,
        src_height: usize,
        x_offset: usize,
        dst_ptr: *mut f32,
        dst_len: usize,
        dst_width: usize,
        dst_height: usize,
        starts_ptr: *const u32,
        starts_len: usize,
        offsets_ptr: *const u32,
        offsets_len: usize,
        sizes_ptr: *const u32,
        sizes_len: usize,
        weights_ptr: *const f64,
        weights_len: usize,
    );
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_vert_conv_u8(
    src: &[u8],
    src_row_bytes: usize,
    x_byte_offset: usize,
    dst: &mut [u8],
    dst_row_bytes: usize,
    dst_height: usize,
    plan: &FlatPlanI16,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if plan.precision < 1 || plan.precision > 30 || src_row_bytes == 0 {
        return false;
    }
    let src_height = src.len() / src_row_bytes;
    if x_byte_offset.saturating_add(dst_row_bytes) > src_row_bytes
        || dst_height.saturating_mul(dst_row_bytes) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_height,
            dst_height,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_vert_conv_u8_base(
                src.as_ptr(),
                src.len(),
                src_row_bytes,
                src_height,
                x_byte_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_row_bytes,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_vert_conv_u8_opt(
                src.as_ptr(),
                src.len(),
                src_row_bytes,
                src_height,
                x_byte_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_row_bytes,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_vert_conv_u8(
    _src: &[u8],
    _src_row_bytes: usize,
    _x_byte_offset: usize,
    _dst: &mut [u8],
    _dst_row_bytes: usize,
    _dst_height: usize,
    _plan: &FlatPlanI16,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_horiz_conv_u8x4(
    src: &[u8],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u8],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI16,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if plan.precision < 1
        || plan.precision > 30
        || src_width > 268_435_456
        || dst_width > 268_435_456
        || src_y_offset.saturating_add(height) > 1_073_741_824
        || src_y_offset
            .saturating_add(height)
            .saturating_mul(src_width * 4)
            > src.len()
        || height.saturating_mul(dst_width * 4) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_width,
            dst_width,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_horiz_conv_u8x4_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_horiz_conv_u8x4_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_horiz_conv_u8x4(
    _src: &[u8],
    _src_width: usize,
    _src_y_offset: usize,
    _dst: &mut [u8],
    _dst_width: usize,
    _height: usize,
    _plan: &FlatPlanI16,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_horiz_conv_u8x1(
    src: &[u8],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u8],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI16,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if plan.precision < 1
        || plan.precision > 30
        || src_y_offset.saturating_add(height) > 1_073_741_824
        || src_y_offset
            .saturating_add(height)
            .saturating_mul(src_width)
            > src.len()
        || height.saturating_mul(dst_width) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_width,
            dst_width,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_horiz_conv_u8x1_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_horiz_conv_u8x1_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_horiz_conv_u8x1(
    _src: &[u8],
    _src_width: usize,
    _src_y_offset: usize,
    _dst: &mut [u8],
    _dst_width: usize,
    _height: usize,
    _plan: &FlatPlanI16,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_horiz_conv_u16x1(
    src: &[u16],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [u16],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanI32,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if plan.precision < 1
        || plan.precision > 62
        || src_y_offset.saturating_add(height) > 1_073_741_824
        || src_y_offset
            .saturating_add(height)
            .saturating_mul(src_width)
            > src.len()
        || height.saturating_mul(dst_width) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_width,
            dst_width,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_horiz_conv_u16x1_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_horiz_conv_u16x1_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_horiz_conv_u16x1(
    _src: &[u16],
    _src_width: usize,
    _src_y_offset: usize,
    _dst: &mut [u16],
    _dst_width: usize,
    _height: usize,
    _plan: &FlatPlanI32,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_vert_conv_u16(
    src: &[u16],
    src_width: usize,
    x_offset: usize,
    dst: &mut [u16],
    dst_width: usize,
    dst_height: usize,
    plan: &FlatPlanI32,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if plan.precision < 1 || plan.precision > 62 || src_width == 0 {
        return false;
    }
    let src_height = src.len() / src_width;
    if x_offset.saturating_add(dst_width) > src_width
        || dst_height.saturating_mul(dst_width) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_height,
            dst_height,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_vert_conv_u16_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_height,
                x_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_vert_conv_u16_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_height,
                x_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
                plan.precision,
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_vert_conv_u16(
    _src: &[u16],
    _src_width: usize,
    _x_offset: usize,
    _dst: &mut [u16],
    _dst_width: usize,
    _dst_height: usize,
    _plan: &FlatPlanI32,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_horiz_conv_f32x1(
    src: &[f32],
    src_width: usize,
    src_y_offset: usize,
    dst: &mut [f32],
    dst_width: usize,
    height: usize,
    plan: &FlatPlanF64,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if src_y_offset.saturating_add(height) > 1_073_741_824
        || src_y_offset
            .saturating_add(height)
            .saturating_mul(src_width)
            > src.len()
        || height.saturating_mul(dst_width) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_width,
            dst_width,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_horiz_conv_f32x1_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_horiz_conv_f32x1_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_y_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_horiz_conv_f32x1(
    _src: &[f32],
    _src_width: usize,
    _src_y_offset: usize,
    _dst: &mut [f32],
    _dst_width: usize,
    _height: usize,
    _plan: &FlatPlanF64,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_vert_conv_f32(
    src: &[f32],
    src_width: usize,
    x_offset: usize,
    dst: &mut [f32],
    dst_width: usize,
    dst_height: usize,
    plan: &FlatPlanF64,
) -> bool {
    let m = mode();
    if m == RattleMode::Rust {
        return false;
    }
    if src_width == 0 {
        return false;
    }
    let src_height = src.len() / src_width;
    if x_offset.saturating_add(dst_width) > src_width
        || dst_height.saturating_mul(dst_width) > dst.len()
        || !valid_plan_1d(
            &plan.starts,
            &plan.offsets,
            &plan.sizes,
            plan.weights.len(),
            src_height,
            dst_height,
        )
    {
        return false;
    }
    unsafe {
        match m {
            RattleMode::Base => fir_rattle_vert_conv_f32_base(
                src.as_ptr(),
                src.len(),
                src_width,
                src_height,
                x_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
            ),
            RattleMode::Opt | RattleMode::All => fir_rattle_vert_conv_f32_opt(
                src.as_ptr(),
                src.len(),
                src_width,
                src_height,
                x_offset,
                dst.as_mut_ptr(),
                dst.len(),
                dst_width,
                dst_height,
                plan.starts.as_ptr(),
                plan.starts.len(),
                plan.offsets.as_ptr(),
                plan.offsets.len(),
                plan.sizes.as_ptr(),
                plan.sizes.len(),
                plan.weights.as_ptr(),
                plan.weights.len(),
            ),
            RattleMode::Rust => unreachable!(),
        }
    }
    true
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_vert_conv_f32(
    _src: &[f32],
    _src_width: usize,
    _x_offset: usize,
    _dst: &mut [f32],
    _dst_width: usize,
    _dst_height: usize,
    _plan: &FlatPlanF64,
) -> bool {
    false
}
