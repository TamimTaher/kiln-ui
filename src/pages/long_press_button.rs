use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::long_press_button::LongPressButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "long-press-button",
    group: BUTTONS_SECTION,
    title: "Long Press Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Acts only after being held down, a fill growing across it meanwhile, for deletes and sends that mustn't happen by accident.",
    intro: "Press and hold: a fill grows from one side of the button to the other, and when it gets there the action runs. Let go early and the fill slides back and nothing happens. It's a lighter guard than a confirm dialog, for actions that are costly to undo: delete, send to everyone, end the call. The fill is the clock, a CSS animation whose end is the confirmation, so what you see is exactly how long is left. Say in the label that it's held, since nothing else tells people. The fill stays with reduced motion, because it's the only sign of progress.",
    file: "src/ui/long_press_button.rs",
    source: include_str!("../ui/long_press_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::long_press_button::LongPressButton;

view! { <LongPressButton on_confirm=move |_| delete_project()>"Hold to delete"</LongPressButton> }"#,
    a11y: "Holding Enter or Space works like holding the pointer, and letting the key go early cancels the same way. A polite status says Confirmed when the hold completes. Holding is hard for some people and impossible with some switch devices, so don't make this the only way to do something essential: offer the same action elsewhere behind an ordinary confirm step.",
    keys: &[("Enter", "Hold to confirm; release early to cancel."), ("Space", "Hold to confirm; release early to cancel.")],
    demos: &[
        ("duration", "Duration", "`duration` is how long the hold takes, in milliseconds; the default is 1500. Shorter for something mild, longer for something you can't take back. The variant is the Button's own: Destructive by default."),
    ],
    demo_source: include_str!("long_press_button.rs"),
    render,
    api: &[(
        "LongPressButton",
        &[
            ("duration", "u32", "1500", "How long it must be held, in milliseconds."),
            ("on_confirm", "Option<Callback<()>>", "None", "Runs once the hold is complete."),
            ("confirmed_label", "String", "\"Confirmed\"", "What screen readers hear then."),
            ("variant", "Variant", "Destructive", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, duration);

// <hero>
fn hero() -> impl IntoView {
    let deleted = RwSignal::new(0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <LongPressButton on_confirm=move |_| deleted.update(|n| *n += 1) size=Size::Lg>"Hold to delete"</LongPressButton>
            <p class="text-sm tabular-nums text-muted-foreground">
                {move || match deleted.get() {
                    0 => "Nothing deleted yet".to_string(),
                    n => format!("Deleted {n} time{}", if n == 1 { "" } else { "s" }),
                }}
            </p>
        </div>
    }
}
// </hero>

// <duration>
fn duration() -> impl IntoView {
    let last = RwSignal::new("Hold either button");
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-4">
                <LongPressButton duration=700 on_confirm=move |_| last.set("Archived") variant=Variant::Outline>"Hold to archive"</LongPressButton>
                <LongPressButton duration=3000 on_confirm=move |_| last.set("Sent to everyone") variant=Variant::Default>"Hold 3s to send to all"</LongPressButton>
            </div>
            <p class="text-sm text-muted-foreground">{move || last.get()}</p>
        </div>
    }
}
// </duration>
