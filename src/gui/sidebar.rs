use gpui_kit::*;

pub struct Sidebar;
impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .h_full()
            .w_12()
            .bg(rgb(0x1E1E1E))
            .hover(|e| e.w_20())
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_center()
                    .justify_center()
                    .text_size(px(40.))
                    .child(
                        img("icon.svg")
                            .w(relative(1.)) // Full width
                            .max_w(px(64.))
                            .h(px(64.))
                            .rounded_xl(),
                    )
                    .child(
                        div()
                            .flex()
                            .child(div().font_weight(FontWeight::BOLD).child("Surreal"))
                            .child(" Nyvo"),
                    ),
            )
    }
}
