use gedk::{Context, IntoElement, Render, Window, div};

pub struct ResizerView {
    pub title: String,
    pub src_dims: (u32, u32),
    pub dst_dims: (u32, u32),
}

impl ResizerView {
    pub fn new(src_dims: (u32, u32), dst_dims: (u32, u32)) -> Self {
        Self {
            title: format!(
                "fast_image_resize GEDK: {}x{} -> {}x{}",
                src_dims.0, src_dims.1, dst_dims.0, dst_dims.1
            ),
            src_dims,
            dst_dims,
        }
    }
}

impl Render for ResizerView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.title.clone())
    }
}
