use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::loading_button::*;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "loading-button",
    group: BUTTONS_SECTION,
    title: "Loading Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Shows a spinner by its label while an action runs and ignores presses until done, on saves and submits that wait on a server.",
    intro: "Set `loading` and the label rolls up and out while a spinner and `loading_text`, such as Saving…, roll in; set it back and the label returns. Without `loading_text` or `spinner_position`, it's the Button's own loading state: a spinner centered over the hidden label. While it loads, presses do nothing and the button keeps its width, so nothing around it jumps. Use it for any action that waits on a request: saving a form, sending a message, syncing data. The two rows share one place and swap with CSS transitions; with reduced motion they only fade.",
    file: "src/ui/loading_button.rs",
    source: include_str!("../ui/loading_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::loading_button::LoadingButton;

view! {
    <LoadingButton loading=saving loading_text="Saving…" on_press=move |_| save()>
        "Save changes"
    </LoadingButton>
}"#,
    a11y: "The spinner and the loading row are hidden from assistive tech; the label at rest keeps naming the button. When loading starts, a polite status inside the button says `loading_text`, or Loading without it. The button is marked aria-disabled and stays focusable while it loads, so a keyboard user who pressed it isn't sent back to the top of the page. With the centered spinner it's the Button's own loading state, which is disabled and aria-busy.",
    keys: &[("Enter", "Activates the button, unless it's loading."), ("Space", "Activates the button, unless it's loading.")],
    demos: &[
        ("spinner_position", "Spinner Position", "`spinner_position` puts the spinner at the start of the label or its end; the end reads well for an action that moves forward, such as Continue. Without `loading_text`, the label stays beside the spinner. Both sides follow the reading direction. The last button sets neither, and gets the Button's centered spinner."),
        ("form", "Form", "In a form, it shows the request is on its way and ignores more presses until it ends. Enter in the field sends the form too, and the handler skips it while a request is out, so the form isn't sent twice."),
    ],
    demo_source: include_str!("loading_button.rs"),
    render,
    api: &[(
        "LoadingButton",
        &[
            ("loading", "Signal<bool>", "—", "Whether the action is running."),
            ("loading_text", "Option<String>", "None", "The label while loading."),
            ("spinner_position", "Option<SpinnerPosition>", "None", "Start or End of the label."),
            ("on_press", "Option<Callback<()>>", "None", "Runs on a press, unless it's loading."),
            ("variant / size", "Variant / Size", "Default / Md", "The Button's own."),
            ("children", "ChildrenFn", "—", "The label at rest."),
        ],
    )],
};

demos!(hero, spinner_position, form);

// <hero>
fn hero() -> impl IntoView {
    let saving = RwSignal::new(false);
    // Stands in for a request to your server.
    let save = move |_| {
        saving.set(true);
        set_timeout(move || saving.set(false), Duration::from_secs(2));
    };
    view! { <LoadingButton loading=saving loading_text="Saving…" on_press=save>"Save changes"</LoadingButton> }
}
// </hero>

// <spinner_position>
fn spinner_position() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <LoadingButton loading=true spinner_position=SpinnerPosition::Start variant=Variant::Secondary>"Sign in"</LoadingButton>
            <LoadingButton loading=true loading_text="Next step" spinner_position=SpinnerPosition::End>"Continue"</LoadingButton>
            <LoadingButton loading=true variant=Variant::Outline>"Sync inbox"</LoadingButton>
        </div>
    }
}
// </spinner_position>

// <form>
fn form() -> impl IntoView {
    use crate::ui::input::Input;
    let sending = RwSignal::new(false);
    let sent = RwSignal::new(false);
    let send = move || {
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        set_timeout(
            move || {
                sending.set(false);
                sent.set(true);
            },
            Duration::from_millis(1500),
        );
    };
    view! {
        <form
            class="flex w-full max-w-sm flex-col gap-2"
            on:submit=move |ev| {
                ev.prevent_default();
                send();
            }
        >
            <div class="flex gap-2">
                <Input attr:aria-label="Email" attr:placeholder="you@example.com" attr:r#type="email" attr:value="ada@example.com" />
                <LoadingButton loading=sending loading_text="Sending…" on_press=move |_| send()>"Subscribe"</LoadingButton>
            </div>
            <p class="text-sm text-muted-foreground">{move || if sent.get() { "Subscribed. Check your inbox." } else { "One email a month, no spam." }}</p>
        </form>
    }
}
// </form>
