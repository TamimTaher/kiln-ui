use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::slide_to_confirm_button::SlideToConfirmButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "slide-to-confirm-button",
    group: BUTTONS_SECTION,
    title: "Slide To Confirm Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A handle to drag from one end of a track to the other, for payments and shutdowns a stray tap must not start.",
    intro: "Instead of a press, the action takes a drag: pull the handle along the track to the far end and it's confirmed. Let go anywhere short of the end and the handle slides home with nothing done. A tap can't do that by accident, in a pocket or on a bumpy train, which is why phones use it to answer calls and power off. Use it for the same kind of step: pay, send money, delete an account. The drag uses pointer capture, so it keeps going if the pointer strays off the track. With reduced motion the handle returns at once.",
    file: "src/ui/slide_to_confirm_button.rs",
    source: include_str!("../ui/slide_to_confirm_button.rs"),
    depends: &[],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::slide_to_confirm_button::SlideToConfirmButton;

view! { <SlideToConfirmButton label="Slide to pay" on_confirm=move |_| pay() /> }"#,
    a11y: "The handle is a slider named by `label`, with its position as a percentage. The arrow keys move it a fifth of the way at a time and End takes it to the end, which confirms; moving focus away part way sends it home. A polite status says the confirmed label. A drag is hard or impossible for some people, and the keys are the way through for them, so keep the label's wording clear about what the slide does.",
    keys: &[
        ("ArrowRight", "Moves the handle a fifth of the way toward the end."),
        ("ArrowLeft", "Moves it a fifth of the way back."),
        ("End", "Moves it to the end and confirms."),
        ("Home", "Sends it back to the start."),
    ],
    demos: &[
        ("controlled", "Controlled", "Pass a signal as `confirmed` to know when it's done and to send the handle back for another go, here from the Reset link. `class` sets the track's width."),
    ],
    demo_source: include_str!("slide_to_confirm_button.rs"),
    render,
    api: &[(
        "SlideToConfirmButton",
        &[
            ("confirmed", "Option<RwSignal<bool>>", "None", "Whether it's confirmed, when you hold that."),
            ("on_confirm", "Option<Callback<()>>", "None", "Runs when the handle reaches the end."),
            ("label", "String", "\"Slide to confirm\"", "The words on the track, and the handle's name."),
            ("confirmed_label", "String", "\"Confirmed\"", "The words once it's confirmed."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks the drag and the keys."),
            ("class", "String", "\"\"", "Classes for the track: its width, mostly."),
        ],
    )],
};

demos!(hero, controlled);

// <hero>
fn hero() -> impl IntoView {
    view! { <SlideToConfirmButton confirmed_label="Paid $48.00" label="Slide to pay $48.00" /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let confirmed = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-3">
            <SlideToConfirmButton class="w-80" confirmed=confirmed confirmed_label="Powering off" label="Slide to power off" />
            <button
                class="text-sm text-muted-foreground underline underline-offset-4 disabled:opacity-50"
                disabled=move || !confirmed.get()
                on:click=move |_| confirmed.set(false)
                type="button"
            >
                "Reset"
            </button>
        </div>
    }
}
// </controlled>
