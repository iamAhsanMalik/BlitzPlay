use crate::state::{
    default_player_profiles, set_active_profile_idx_synced, use_player_state, ControlCategory,
    PlayerControlId, PlayerProfile,
};
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    ArrowLeft, ArrowLeftRight, ArrowRight, Check, Copy, Plus, RotateCcw, SlidersHorizontal, Trash2,
    X,
};

#[component]
pub fn CustomizePlayerModal() -> Element {
    let mut state = use_player_state();
    let mut target_zone = use_signal(|| "left");
    let mut new_profile_name = use_signal(String::new);

    if !(state.customize_open)() {
        return rsx! {};
    }

    let profiles = state.profiles.read().clone();
    let active_idx = (state.active_profile_idx)().min(profiles.len().saturating_sub(1));
    let active_prof = profiles[active_idx].clone();

    let mut create_profile = move || {
        let name = (new_profile_name)().trim().to_string();
        let final_name = if name.is_empty() {
            format!("Profile {}", state.profiles.read().len() + 1)
        } else {
            name
        };
        let clone_base = state.profiles.read()[active_idx].clone();
        state.profiles.write().push(PlayerProfile {
            name: final_name.clone(),
            left: clone_base.left,
            right: clone_base.right,
        });
        let idx = state.profiles.read().len() - 1;
        set_active_profile_idx_synced(state, idx);
        new_profile_name.set(String::new());
        state.show_osd("Profile Created", &final_name);
    };

    rsx! {
        div {
            class: "vlc-modal-backdrop",
            "data-testid": "customize-player-modal",
            onclick: move |_| state.customize_open.set(false),
            div {
                class: "vlc-customize-modal",
                onclick: move |evt| evt.stop_propagation(),

                // Header
                div { class: "vlc-cust-head",
                    div { class: "vlc-cust-title-wrap",
                        SlidersHorizontal { size: "16px" }
                        div {
                            h2 { class: "vlc-cust-title", "Customize Player" }
                            p { class: "vlc-cust-sub", "Choose a profile, arrange Left/Right bar zones, or toggle controls below. Updates apply live." }
                        }
                    }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Close Customize Player",
                        onclick: move |_| state.customize_open.set(false),
                        X { size: "16px" }
                    }
                }

                // Clean 2-Row Profiles Bar
                div { class: "vlc-cust-profiles",
                    div { class: "vlc-cust-profiles-row",
                        span { class: "vlc-cust-label", "Profile" }
                        div { class: "vlc-cust-profile-pills",
                            for (idx, prof) in profiles.iter().cloned().enumerate() {
                                button {
                                    key: "prof-{idx}-{prof.name}",
                                    class: if idx == active_idx { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                    r#type: "button",
                                    "data-testid": "profile-pill-{prof.name.to_lowercase()}",
                                    onclick: move |_| state.active_profile_idx.set(idx),
                                    "{prof.name}"
                                }
                            }
                        }
                        div { class: "vlc-cust-profile-actions",
                            button {
                                class: "vlc-icon-btn vlc-cust-icon-square",
                                r#type: "button",
                                title: "Duplicate current profile",
                                aria_label: "Duplicate current profile",
                                onclick: move |_| {
                                    let base = state.profiles.read()[active_idx].clone();
                                    let copy_name = format!("{} (Copy)", base.name);
                                    state.profiles.write().push(PlayerProfile {
                                        name: copy_name,
                                        left: base.left,
                                        right: base.right,
                                    });
                                    let idx = state.profiles.read().len() - 1;
                                    set_active_profile_idx_synced(state, idx);
                                },
                                Copy { size: "13px" }
                            }
                            if profiles.len() > 1 {
                                button {
                                    class: "vlc-icon-btn vlc-cust-icon-square",
                                    r#type: "button",
                                    title: "Delete current profile",
                                    aria_label: "Delete current profile",
                                    onclick: move |_| {
                                        let removed = {
                                            let mut profs = state.profiles.write();
                                            if profs.len() > 1 && active_idx < profs.len() {
                                                profs.remove(active_idx);
                                                true
                                            } else {
                                                false
                                            }
                                        };
                                        if removed {
                                            set_active_profile_idx_synced(state, active_idx.saturating_sub(1));
                                        }
                                    },
                                    Trash2 { size: "13px" }
                                }
                            }
                        }
                    }

                    div { class: "vlc-cust-create-row",
                        input {
                            class: "vlc-cust-input vlc-cust-input-full",
                            r#type: "text",
                            placeholder: "Create a custom profile (e.g. Cinema, Study, Podcast)...",
                            value: "{new_profile_name}",
                            onfocus: move |_| state.input_focused.set(true),
                            onblur: move |_| state.input_focused.set(false),
                            oninput: move |evt| new_profile_name.set(evt.value()),
                            onkeydown: move |evt| {
                                if evt.code() == Code::Enter {
                                    evt.prevent_default();
                                    create_profile();
                                }
                            },
                        }
                        button {
                            class: "vlc-btn-secondary vlc-cust-create-btn",
                            r#type: "button",
                            onclick: move |_| create_profile(),
                            Plus { size: "13px" }
                            span { "Create Profile" }
                        }
                    }
                }

                // Live Mini Player Bar Preview
                div { class: "vlc-cust-preview",
                    div { class: "vlc-cust-preview-left",
                        for (i, ctrl) in active_prof.left.iter().copied().enumerate() {
                            span {
                                key: "prev-l-{i}-{ctrl.short_label()}",
                                class: if ctrl == PlayerControlId::Play {
                                    "vlc-cust-prev-chip vlc-cust-prev-play"
                                } else {
                                    "vlc-cust-prev-chip"
                                },
                                "{ctrl.short_label()}"
                            }
                        }
                    }
                    div { class: "vlc-cust-preview-seek",
                        span { class: "vlc-mono", "02:38" }
                        div { class: "vlc-cust-preview-track",
                            div { class: "vlc-cust-preview-fill" }
                        }
                        span { class: "vlc-mono", "14:48" }
                    }
                    div { class: "vlc-cust-preview-right",
                        for (i, ctrl) in active_prof.right.iter().copied().enumerate() {
                            span {
                                key: "prev-r-{i}-{ctrl.short_label()}",
                                class: "vlc-cust-prev-chip",
                                "{ctrl.short_label()}"
                            }
                        }
                    }
                }

                // Editable Live Zones
                div { class: "vlc-cust-zones",
                    div {
                        class: if (target_zone)() == "left" { "vlc-cust-zone vlc-cust-zone-active" } else { "vlc-cust-zone" },
                        onclick: move |_| target_zone.set("left"),
                        div { class: "vlc-cust-zone-head",
                            span { "LEFT ZONE · Transport" }
                            span { class: "vlc-mono", "{active_prof.left.len()} items" }
                        }
                        div { class: "vlc-cust-slots",
                            for (i, ctrl) in active_prof.left.iter().copied().enumerate() {
                                div { key: "lz-{i}-{ctrl.label()}", class: "vlc-cust-slot",
                                    span { "{ctrl.label()}" }
                                    if i > 0 {
                                        button {
                                            class: "vlc-slot-op",
                                            r#type: "button",
                                            aria_label: "Move left",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if let Some(p) = state.profiles.write().get_mut(active_idx) { if i > 0 && i < p.left.len() { p.left.swap(i - 1, i); } }
                                            },
                                            ArrowLeft { size: "11px" }
                                        }
                                    }
                                    if i + 1 < active_prof.left.len() {
                                        button {
                                            class: "vlc-slot-op",
                                            r#type: "button",
                                            aria_label: "Move right",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if let Some(p) = state.profiles.write().get_mut(active_idx) { if i + 1 < p.left.len() { p.left.swap(i, i + 1); } }
                                            },
                                            ArrowRight { size: "11px" }
                                        }
                                    }
                                    if ctrl != PlayerControlId::Play {
                                        button {
                                            class: "vlc-slot-op",
                                            r#type: "button",
                                            title: "Move to Right Zone",
                                            aria_label: "Move to Right Zone",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                let mut profs = state.profiles.write();
                                                if let Some(p) = profs.get_mut(active_idx) {
                                                    if i < p.left.len() {
                                                        p.left.remove(i);
                                                        if !p.right.contains(&ctrl) {
                                                            p.right.push(ctrl);
                                                        }
                                                    }
                                                }
                                            },
                                            ArrowLeftRight { size: "11px" }
                                        }
                                        button {
                                            class: "vlc-slot-op vlc-slot-rm",
                                            r#type: "button",
                                            aria_label: "Remove control",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if let Some(p) = state.profiles.write().get_mut(active_idx) { if i < p.left.len() { p.left.remove(i); } }
                                            },
                                            X { size: "11px" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div {
                        class: if (target_zone)() == "right" { "vlc-cust-zone vlc-cust-zone-active" } else { "vlc-cust-zone" },
                        onclick: move |_| target_zone.set("right"),
                        div { class: "vlc-cust-zone-head",
                            span { "RIGHT ZONE · Tools & Panels" }
                            span { class: "vlc-mono", "{active_prof.right.len()} items" }
                        }
                        div { class: "vlc-cust-slots",
                            for (i, ctrl) in active_prof.right.iter().copied().enumerate() {
                                div { key: "rz-{i}-{ctrl.label()}", class: "vlc-cust-slot",
                                    span { "{ctrl.label()}" }
                                    if i > 0 {
                                        button {
                                            class: "vlc-slot-op",
                                            r#type: "button",
                                            aria_label: "Move left",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if let Some(p) = state.profiles.write().get_mut(active_idx) { if i > 0 && i < p.right.len() { p.right.swap(i - 1, i); } }
                                            },
                                            ArrowLeft { size: "11px" }
                                        }
                                    }
                                    if i + 1 < active_prof.right.len() {
                                        button {
                                            class: "vlc-slot-op",
                                            r#type: "button",
                                            aria_label: "Move right",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if let Some(p) = state.profiles.write().get_mut(active_idx) { if i + 1 < p.right.len() { p.right.swap(i, i + 1); } }
                                            },
                                            ArrowRight { size: "11px" }
                                        }
                                    }
                                    button {
                                        class: "vlc-slot-op",
                                        r#type: "button",
                                        title: "Move to Left Zone",
                                        aria_label: "Move to Left Zone",
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            let mut profs = state.profiles.write();
                                            if let Some(p) = profs.get_mut(active_idx) {
                                                if i < p.right.len() {
                                                    p.right.remove(i);
                                                    if !p.left.contains(&ctrl) {
                                                        p.left.push(ctrl);
                                                    }
                                                }
                                            }
                                        },
                                        ArrowLeftRight { size: "11px" }
                                    }
                                    button {
                                        class: "vlc-slot-op vlc-slot-rm",
                                        r#type: "button",
                                        aria_label: "Remove control",
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            if let Some(p) = state.profiles.write().get_mut(active_idx) { if i < p.right.len() { p.right.remove(i); } }
                                        },
                                        X { size: "11px" }
                                    }
                                }
                            }
                        }
                    }
                }

                // Grouped Controls Palette with Active Zone State
                div { class: "vlc-cust-palette-wrap",
                    div { class: "vlc-cust-zone-head",
                        span { "CONTROLS LIBRARY · click to toggle in {target_zone().to_uppercase()} zone" }
                        span { class: "vlc-cust-legend", "L / R shows active zone" }
                    }
                    div { class: "vlc-cust-groups",
                        for cat in ControlCategory::ALL {
                            div { key: "cat-{cat.label()}", class: "vlc-cust-group",
                                span { class: "vlc-cust-group-title", "{cat.label()}" }
                                div { class: "vlc-cust-palette",
                                    for ctrl in PlayerControlId::PALETTE.into_iter().filter(|c| c.category() == cat) {
                                        {
                                            let in_left = active_prof.left.contains(&ctrl);
                                            let in_right = active_prof.right.contains(&ctrl);
                                            let is_added = in_left || in_right;
                                            let zone_tag = if in_left { "L" } else if in_right { "R" } else { "" };
                                            rsx! {
                                                button {
                                                    key: "pal-{ctrl.label()}",
                                                    class: if is_added { "vlc-cust-tile vlc-cust-tile-added" } else { "vlc-cust-tile" },
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let mut profs = state.profiles.write();
                                                        let Some(p) = profs.get_mut(active_idx) else { return; };
                                                        if (target_zone)() == "left" {
                                                            if let Some(pos) = p.left.iter().position(|c| *c == ctrl) {
                                                                if ctrl != PlayerControlId::Play {
                                                                    p.left.remove(pos);
                                                                }
                                                            } else {
                                                                p.right.retain(|c| *c != ctrl);
                                                                p.left.push(ctrl);
                                                            }
                                                        } else if let Some(pos) = p.right.iter().position(|c| *c == ctrl) {
                                                            p.right.remove(pos);
                                                        } else if ctrl != PlayerControlId::Play {
                                                            p.left.retain(|c| *c != ctrl);
                                                            p.right.push(ctrl);
                                                        }
                                                    },
                                                    if is_added {
                                                        Check { size: "12px" }
                                                    } else {
                                                        Plus { size: "12px" }
                                                    }
                                                    span { "{ctrl.label()}" }
                                                    if !zone_tag.is_empty() {
                                                        span { class: "vlc-cust-zone-pill", "{zone_tag}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Footer
                div { class: "vlc-cust-footer",
                    button {
                        class: "vlc-btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            state.profiles.set(default_player_profiles());
                            set_active_profile_idx_synced(state, 0);
                        },
                        RotateCcw { size: "13px" }
                        span { "Reset All Profiles" }
                    }
                    button {
                        class: "vlc-btn-accent",
                        r#type: "button",
                        onclick: move |_| state.customize_open.set(false),
                        "Save & Close"
                    }
                }
            }
        }
    }
}
