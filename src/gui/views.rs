use std::any::TypeId;

use gpui_kit::*;

use super::sidebar::{self, Sidebar};

mod main;
mod settings;

pub use main::MainView;
pub use settings::SettingsView;

pub struct Interface {
    sidebar: Entity<Sidebar>,
}

impl Interface {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.observe_global::<Navigation>(|_, cx| cx.notify())
            .detach();

        Self {
            sidebar: cx.new(Sidebar::new),
        }
    }
}

impl Render for Interface {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .size_full()
            // The sidebar itself comes last, so it paints above the active view
            // when it expands.
            .child(sidebar::placeholder())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(cx.global::<Navigation>().current.clone()),
            )
            .child(self.sidebar.clone())
    }
}

pub struct Navigation {
    pub current: AnyView,
}

impl Global for Navigation {}

impl Navigation {
    pub fn init(cx: &mut App) {
        let current = cx.new(|_| MainView).into();
        cx.set_global(Navigation { current });
    }

    /// Whether the active view is a `V`.
    pub fn is_current<V: 'static>(cx: &App) -> bool {
        cx.global::<Navigation>().current.entity_type() == TypeId::of::<V>()
    }

    pub fn navigate<T: Render>(cx: &mut App, view: T) {
        let view = cx.new(|_| view).into();
        cx.update_global::<Navigation, _>(|nav, _| nav.current = view);
    }
}
