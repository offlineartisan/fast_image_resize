use fast_image_resize_gedk::dsp::{FilterType, resize_u8x4};
use fast_image_resize_gedk::ui::ResizerView;

fn main() {
    let view = ResizerView::new((256, 192), (113, 85));
    let src = vec![128u8; 256 * 192 * 4];
    let mut dst = vec![0u8; 113 * 85 * 4];
    resize_u8x4(&src, 256, 192, &mut dst, 113, 85, FilterType::Lanczos3);
    println!("{} (first pixel = {:?})", view.title, &dst[..4]);
}
