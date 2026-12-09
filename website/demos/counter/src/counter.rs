use gpui::{Context, IntoElement, Window, WindowAppearance, div, prelude::*, px, rgb};

#[derive(Default)]
pub struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (background, button, text) = match window.appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => {
                (0xf5f5f5, 0x171717, 0xffffff)
            }
            WindowAppearance::Dark | WindowAppearance::VibrantDark => {
                (0x171717, 0xe5e5e5, 0x171717)
            }
        };

        div()
            .size_full()
            .bg(rgb(background))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("counter")
                    .cursor_pointer()
                    .rounded(px(6.))
                    .px_5()
                    .py_3()
                    .bg(rgb(button))
                    .text_color(rgb(text))
                    .child(format!("Count: {}", self.count))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
