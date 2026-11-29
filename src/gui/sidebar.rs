use std::time::Duration;

use gpui_kit::base::{Transition, TransitionState, animation::ease_in_out_cubic};
use gpui_kit::component::{
    ActiveTheme as _, Icon, Selectable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::views::{MainView, Navigation, SettingsView};

/// Width of the collapsed sidebar (`w_12`), not counting its border.
const COLLAPSED_WIDTH: Pixels = px(48.);
const EXPANDED_WIDTH: Pixels = px(224.);
/// Drawn outside the widths above. Inside them, an even 48px leaves room to
/// center the 32px buttons and 16px icons on whole pixels.
const BORDER_WIDTH: Pixels = px(1.);

/// The space the collapsed sidebar takes up in the layout. The sidebar itself
/// is placed over it, so expanding overlays the active view instead of
/// pushing it aside.
pub fn placeholder() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .w(COLLAPSED_WIDTH + BORDER_WIDTH)
        .h_full()
}

/// The app's main navigation. Shows only icons until hovered, then slides open
/// to reveal the logo and the labels.
pub struct Sidebar {
    hovered: bool,
    width: TransitionState<Pixels>,
    label_opacity: TransitionState<f32>,
}

impl Sidebar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Move the highlight along when the active view changes.
        cx.observe_global::<Navigation>(|_, cx| cx.notify())
            .detach();

        Self {
            hovered: false,
            width: TransitionState::default(),
            label_opacity: TransitionState::default(),
        }
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = self
            .width
            .sample(
                if self.hovered {
                    EXPANDED_WIDTH
                } else {
                    COLLAPSED_WIDTH
                },
                Transition::new(Duration::from_millis(200)).ease(ease_in_out_cubic),
                window,
                cx,
            )
            .value;
        // Labels fade in once the panel has started to open, and fade out
        // quickly when it closes so they never get squeezed against the edge.
        let label_opacity = self
            .label_opacity
            .sample(
                if self.hovered { 1. } else { 0. },
                if self.hovered {
                    Transition::new(Duration::from_millis(150)).delay(Duration::from_millis(50))
                } else {
                    Transition::new(Duration::from_millis(100))
                },
                window,
                cx,
            )
            .value;

        let theme = cx.theme();

        v_flex()
            .id("sidebar")
            .absolute()
            .top_0()
            .left_0()
            .h_full()
            .w(width + BORDER_WIDTH)
            .overflow_hidden()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .border_r(BORDER_WIDTH)
            .border_color(theme.sidebar_border)
            .when(width > COLLAPSED_WIDTH, |this| this.shadow_lg())
            // Keep clicks from reaching the view underneath while expanded.
            .occlude()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.hovered = *hovered;
                cx.notify();
            }))
            .child(logo(label_opacity))
            .child(v_flex().flex_1().gap_1().p_2().child(nav_button(
                "nav-home",
                "Home",
                "icons/house.svg",
                || MainView,
                label_opacity,
                cx,
            )))
            .child(v_flex().gap_1().p_2().child(nav_button(
                "nav-settings",
                "Settings",
                "icons/settings.svg",
                || SettingsView,
                label_opacity,
                cx,
            )))
    }
}

/// App icon followed by the wordmark. The icon is centered in the collapsed
/// sidebar, the wordmark starts right where the collapsed sidebar ends.
fn logo(label_opacity: f32) -> impl IntoElement {
    h_flex()
        .flex_shrink_0()
        .p_2()
        .gap_2()
        .child(img("icon.svg").flex_shrink_0().size_8().rounded_lg())
        .child(
            h_flex()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_lg()
                .opacity(label_opacity)
                .child(div().font_weight(FontWeight::BOLD).child("Surreal"))
                .child(" Nyvo"),
        )
}

/// A button that opens the view built by `view`, highlighted while a view of
/// that type is active. The icon stays in place, centered in the collapsed
/// sidebar, while the label is clipped by the sidebar's edge as it animates.
fn nav_button<V: Render>(
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    view: fn() -> V,
    label_opacity: f32,
    cx: &App,
) -> Button {
    let active = Navigation::is_current::<V>(cx);
    let theme = cx.theme();

    Button::new(id)
        .ghost()
        .selected(active)
        .w_full()
        // The button clips its content at the padding edge. Collapsed, right
        // padding would put that edge flush against the icon, and rounding at
        // fractional scale factors could shave off its last pixel. The icon is
        // still centered: 8px in from either side of the 32px button.
        .pl_2()
        .pr_0()
        .accessibility_label(label)
        .map(|this| {
            if active {
                this.bg(theme.sidebar_accent)
                    .text_color(theme.sidebar_accent_foreground)
                    .font_medium()
            } else {
                this.text_color(theme.muted_foreground)
            }
        })
        .child(
            h_flex()
                .w_full()
                .gap_2()
                .child(Icon::empty().path(icon).size_4())
                .child(div().flex_shrink_0().opacity(label_opacity).child(label)),
        )
        .on_click(move |_, _, cx| {
            if !Navigation::is_current::<V>(cx) {
                Navigation::navigate(cx, view());
            }
        })
}
