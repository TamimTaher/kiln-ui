use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::success_button::SuccessButton;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "success-button",
    group: BUTTONS_SECTION,
    title: "Success Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Turns green from the center, draws a check and says Saved when the action worked, then goes back to rest.",
    intro: "When the action succeeds, green spreads out from the middle of the button, a check draws itself stroke by stroke and the label gives way to a short word of your choosing: Saved, Sent, Added. A moment later it all goes back. The answer arrives exactly where the person is looking, so no toast is needed. It shows the success as soon as it's pressed, which suits actions that can't fail; for anything that talks to a server, hold `success` yourself and set it when the work is really done. The width holds through both states. With reduced motion the change only fades.",
    file: "src/ui/success_button.rs",
    source: include_str!("../ui/success_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::success_button::SuccessButton;

view! { <SuccessButton on_press=move |_| save() success_label="Saved">"Save changes"</SuccessButton> }"#,
    a11y: "The button keeps its name, the resting label, in both states, and a polite status says the success label when it shows. While the success shows the button is marked aria-disabled and ignores presses, but keeps focus, so a keyboard user isn't thrown elsewhere. The success label is white on a dark green; if you change `success_color`, keep it dark enough for white text.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("controlled", "After the Work Is Done", "Pass a signal as `success` and set it when your own work finishes. Here a pretend save takes a second, then succeeds. Nothing shows until then, so pair it with your own loading state for slow work."),
        ("stay", "Staying Done", "`reset_delay` is how long the success stays, in milliseconds; the default is 2000. Zero keeps it, for one-time actions such as joining a waitlist."),
    ],
    demo_source: include_str!("success_button.rs"),
    render,
    api: &[(
        "SuccessButton",
        &[
            ("success", "Option<RwSignal<bool>>", "None", "Whether the success shows, when you hold that."),
            ("success_label", "String", "\"Done\"", "The label while it shows."),
            ("reset_delay", "u64", "2000", "How long it stays, in milliseconds. 0 keeps it."),
            ("on_press", "Option<Callback<()>>", "None", "Runs on a press, unless the success is showing."),
            ("success_color", "Option<String>", "emerald 700", "The success color."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("children", "ChildrenFn", "required", "The label at rest."),
        ],
    )],
};

demos!(hero, controlled, stay);

// <hero>
fn hero() -> impl IntoView {
    view! { <SuccessButton size=Size::Lg success_label="Saved">"Save changes"</SuccessButton> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let saved = RwSignal::new(false);
    let saving = RwSignal::new(false);
    // A pretend request that takes a second.
    let save = move |_| {
        if saving.get_untracked() {
            return;
        }
        saving.set(true);
        set_timeout(
            move || {
                let _ = saving.try_set(false);
                let _ = saved.try_set(true);
            },
            Duration::from_secs(1),
        );
    };
    view! {
        <div class="flex items-center gap-3">
            <SuccessButton on_press=save success=saved success_label="Sent" variant=Variant::Outline>"Send invite"</SuccessButton>
            <span class="w-16 text-sm text-muted-foreground">{move || saving.get().then_some("Sending…")}</span>
        </div>
    }
}
// </controlled>

// <stay>
fn stay() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <SuccessButton reset_delay=0 success_label="You're on the list">"Join the waitlist"</SuccessButton>
            <SuccessButton reset_delay=800 success_label="Added" variant=Variant::Secondary>"Add to cart"</SuccessButton>
        </div>
    }
}
// </stay>
