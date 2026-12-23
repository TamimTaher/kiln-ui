use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::countdown_button::CountdownButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "countdown-button",
    group: BUTTONS_SECTION,
    title: "Countdown Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Runs its action, then counts the seconds down in its label until it works again, to resend a code or retry after a rate limit.",
    intro: "Press it and your handler runs, then the label counts down, Wait 30s, Wait 29s, while presses do nothing. A fill behind the label drains as the time runs out. When it's empty the label comes back, the button works again and `on_complete` fires. Use it for a Resend code button after a text message, or a retry that a server limits. The digits are tabular and the longest count is laid out unseen, so the width never moves. The fill is the clock: a CSS animation lasting `seconds`, whose end is the count's end, so it can't drift.",
    file: "src/ui/countdown_button.rs",
    source: include_str!("../ui/countdown_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::countdown_button::CountdownButton;

view! {
    <CountdownButton on_press=move |_| resend_code() seconds=30>"Resend code"</CountdownButton>
}"#,
    a11y: "The fill and the counting label are hidden from assistive tech; the label at rest keeps naming the button. When the count starts, a polite status inside the button says the first count once, such as Resend in 30s; it doesn't read every second. While counting, the button is marked aria-disabled and ignores presses, but keeps its focus.",
    keys: &[
        ("Enter", "Runs the action and starts the count, unless it's counting."),
        ("Space", "Runs the action and starts the count, unless it's counting."),
    ],
    demos: &[
        ("controlled", "Controlled", "Turn off `auto_start` and pass `running` to start the count yourself, here once the server answers that there were too many attempts. Set it back to false in `on_complete`. The handler ignores presses while the request is out, and the label says Checking…."),
        ("plain", "Without the Fill", "`show_progress` false leaves out the draining fill, so only the label counts. Next to it, the same button with the fill."),
    ],
    demo_source: include_str!("countdown_button.rs"),
    render,
    api: &[(
        "CountdownButton",
        &[
            ("seconds", "u32", "30", "How long it waits, in seconds."),
            ("auto_start", "bool", "true", "Starts counting when pressed."),
            ("counting_label", "Option<Callback<u32, String>>", "\"Wait {n}s\"", "The label while it counts, from the seconds left."),
            ("running", "Option<Signal<bool>>", "None", "Whether it's counting, when you hold that."),
            ("on_press", "Option<Callback<()>>", "None", "Runs on a press, unless it's counting."),
            ("on_complete", "Option<Callback<()>>", "None", "Called when the count reaches zero."),
            ("show_progress", "bool", "true", "The draining fill behind the label."),
            ("variant / size", "Variant / Size", "Default / Md", "The Button's own."),
            ("--countdown-button-duration", "CSS variable", "30s", "The whole count; set from `seconds`."),
        ],
    )],
};

demos!(hero, controlled, plain);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <CountdownButton counting_label=|left: u32| format!("Resend in {left}s") seconds=15 variant=Variant::Outline>
            "Resend code"
        </CountdownButton>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let sending = RwSignal::new(false);
    let limited = RwSignal::new(false);
    // The wait starts only once the server has answered, with its own
    // retry-after; a failed request would leave the button ready.
    let retry = move |_| {
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        set_timeout(
            move || {
                sending.set(false);
                limited.set(true);
            },
            std::time::Duration::from_millis(800),
        );
    };
    view! {
        <div class="flex flex-col items-center gap-2">
            <CountdownButton
                auto_start=false
                counting_label=|left: u32| format!("Try again in {left}s")
                on_complete=move |_| limited.set(false)
                on_press=retry
                running=limited
                seconds=10
            >
                {move || if sending.get() { "Checking…" } else { "Retry payment" }}
            </CountdownButton>
            <p class="text-sm text-muted-foreground">{move || if limited.get() { "Too many attempts." } else { "Your card was declined." }}</p>
        </div>
    }
}
// </controlled>

// <plain>
fn plain() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <CountdownButton seconds=5 show_progress=false variant=Variant::Secondary>"Refresh"</CountdownButton>
            <CountdownButton seconds=5 variant=Variant::Secondary>"Refresh"</CountdownButton>
        </div>
    }
}
// </plain>
