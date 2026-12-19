use crate::components::{
    eq_popover::EqualizerPopover, player_bar::PlayerBar, queue_drawer::QueueDrawer,
    sidebar::LibrarySidebar, stage::MainStage,
};
use crate::state::PlayerState;
use dioxus::prelude::*;

mod components;
mod state;

fn main() {
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    let state = use_context_provider(PlayerState::new);
    let theme_attr = if (state.dark_mode)() { "dark" } else { "light" };

    rsx! {
        document::Stylesheet { href: dioxus_components::THEME }
        document::Stylesheet { href: asset!("/assets/vlc.css") }
        div {
            class: "vlc-shell",
            "data-vlc-theme": theme_attr,
            "data-theme": theme_attr,
            if !(state.mini_player)() {
                div { class: "vlc-body",
                    LibrarySidebar {}
                    MainStage {}
                    QueueDrawer {}
                }
            }
            EqualizerPopover {}
            PlayerBar {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vlc_shell_renders_with_dioxus_ui_via_ssr() {
        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("VLC UI"));
        assert!(html.contains("Sintel (Open Movie)"));
        assert!(html.contains("Playback controls"));
    }
}
