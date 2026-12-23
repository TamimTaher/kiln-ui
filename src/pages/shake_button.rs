use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::shake_button::ShakeButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shake-button",
    group: BUTTONS_SECTION,
    title: "Shake Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Shakes its head side to side when you tell it to, the way a login box refuses a wrong password.",
    intro: "Set its `shake` signal and the button jolts left and right a few times and settles, a quick no. It sets the signal back when the shake ends, so the next refusal shakes again without any bookkeeping on your side. Use it when a press can't go through: a form with errors, a wrong code, an empty cart. Pair it with a message that says why, because the shake alone only says no. It's one CSS keyframe animation on a Button. With reduced motion it dims for a moment instead of moving.",
    file: "src/ui/shake_button.rs",
    source: include_str!("../ui/shake_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::shake_button::ShakeButton;

let shake = RwSignal::new(false);
view! {
    <ShakeButton on:click=move |_| if !form_is_valid() { shake.set(true) } shake=shake>
        "Sign in"
    </ShakeButton>
}"#,
    a11y: "A shake is invisible to a screen reader and easy to miss for anyone looking elsewhere, so it must never be the only sign that something went wrong. Show the reason in text and announce it, with an alert or a live region as in the demo. The button stays enabled and keeps focus through the shake.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("tune", "Distance and Duration", "`distance` is how far it travels to each side in pixels (4 by default) and `duration` the whole shake in milliseconds (400). A small quick shake is a polite no; a wide slow one is a firm one."),
    ],
    demo_source: include_str!("shake_button.rs"),
    render,
    api: &[(
        "ShakeButton",
        &[
            ("shake", "RwSignal<bool>", "required", "Set it to shake once; the button sets it back."),
            ("distance", "Option<u32>", "4", "Travel to each side, in pixels."),
            ("duration", "Option<u32>", "400", "The whole shake, in milliseconds."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    let shake = RwSignal::new(false);
    let code = RwSignal::new(String::new());
    let message = RwSignal::new("");
    let check = move |_| {
        if code.get_untracked() == "1234" {
            message.set("Unlocked.");
        } else {
            message.set("Wrong code. Try 1234.");
            shake.set(true);
        }
    };
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex items-center gap-2">
                <input
                    aria-label="Code"
                    class="h-8 w-24 rounded-control border border-input bg-background px-2.5 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                    inputmode="numeric"
                    on:input=move |ev| code.set(event_target_value(&ev))
                    placeholder="Code"
                />
                <ShakeButton on:click=check shake=shake>"Unlock"</ShakeButton>
            </div>
            <p class="h-5 text-sm text-muted-foreground" role="status">{move || message.get()}</p>
        </div>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    let soft = RwSignal::new(false);
    let firm = RwSignal::new(false);
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ShakeButton distance=2u32 duration=250u32 on:click=move |_| soft.set(true) shake=soft variant=Variant::Outline>"A polite no"</ShakeButton>
            <ShakeButton distance=10u32 duration=600u32 on:click=move |_| firm.set(true) shake=firm variant=Variant::Destructive>"A firm no"</ShakeButton>
        </div>
    }
}
// </tune>
