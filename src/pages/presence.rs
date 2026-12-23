use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::presence::Presence;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "presence",
    group: "Utilities",
    title: "Presence",
    icon: crate::icons::NAV_PRESENCE,
    summary: "Keep an element mounted until its exit animation ends, then remove it, so a popover, panel or toast animates out instead of vanishing.",
    intro: "Presence mounts an element when `present` turns true and keeps it mounted after it turns false, until the element's exit animation ends, then removes it. The element inside takes data-state open or closed, so its enter and exit animations are plain CSS keyed on that.",
    file: "src/ui/presence.rs",
    source: include_str!("../ui/presence.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::presence::Presence;

let present = RwSignal::new(false);
view! {
    <Presence present=present>
        <div class="data-[state=closed]:animate-[fade-out_150ms_forwards] data-[state=open]:animate-[fade-in_150ms]">
            "Content"
        </div>
    </Presence>
}"#,
    a11y: "Presence adds no element a screen reader meets and no keys: the wrapper is display: contents. Once the exit ends the element is gone from the page, so focus inside it should move back to the control that showed it.",
    keys: &[("Enter", "Activates the focused button."), ("Space", "Activates the focused button.")],
    demos: &[],
    demo_source: include_str!("presence.rs"),
    render,
    api: &[(
        "Presence",
        &[
            ("present", "Signal<bool>", "—", "Whether it's shown."),
            ("lazy_mount", "bool", "true", "Not mounted until first shown."),
            ("unmount_on_exit", "bool", "true", "Removed after the exit; otherwise hidden."),
            ("on_exit_complete", "Option<Callback<()>>", "None", "Called when the exit animation ends."),
            ("children", "ChildrenFn", "—", "One element, which takes data-state."),
        ],
    )],
};

demos!(hero);

// <hero>
/// Fade, a 2% zoom and a 1.25rem slide, in and out over 150ms.
const KEYFRAMES: &str = "@keyframes presence-demo-in{from{opacity:0;transform:translateY(1.25rem) scale(.98)}}@keyframes presence-demo-out{to{opacity:0;transform:translateY(1.25rem) scale(.98)}}";

fn hero() -> impl IntoView {
    let present = RwSignal::new(false);
    view! {
        <div class="relative">
            <style>{KEYFRAMES}</style>
            <Button on:click=move |_| present.update(|p| *p = !*p) variant=Variant::Outline>"Toggle"</Button>
            <Presence present=present>
                <div class="absolute bottom-full left-1/2 mb-2 origin-bottom -translate-x-1/2 rounded-[8px] border bg-muted px-4 py-2 text-sm data-[state=closed]:animate-[presence-demo-out_150ms_ease_forwards] data-[state=open]:animate-[presence-demo-in_150ms_ease]">
                    "Content"
                </div>
            </Presence>
        </div>
    }
}
// </hero>
