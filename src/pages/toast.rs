use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::toast::{self, ToastAction, ToastOptions, ToastType};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "toast",
    group: "Feedback",
    title: "Toast",
    icon: crate::icons::BELL,
    summary: "Toast notifications: success, error and loading toasts that leave on their own, read by screen readers without moving focus.",
    intro: "A toast is a short notice at the edge of the screen after something happens, such as Event created with an Undo button, and it leaves on its own a few seconds later. Focus stays where it was, so people keep working while a screen reader reads it out. Here it's built from its own parts, with functions you call from anywhere. For a message that has to stay until someone deals with it, put an Alert in the page instead.",
    file: "src/ui/toast.rs",
    source: include_str!("../ui/toast.rs"),
    depends: &["button", "spinner"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::toast::{self, ToastOptions, Toaster};

// Once, near the root:
view! { <Toaster /> }

// Then from any handler:
toast::add(ToastOptions { title: Some("Event created".into()), ..Default::default() });"#,
    a11y: "Toaster renders a viewport labeled Notifications that is a polite live region. Each toast is a non-modal dialog named by its title and described by its description, so a screen reader reads it while focus stays put. One with `high_priority` set is an alertdialog instead. Pointing at the viewport, keyboard focus inside it and leaving the window pause the timers. A toast leaves on its own, so never make its button the only way to do something.",
    keys: &[
        ("F6", "Moves focus to the toast viewport and pauses every toast."),
        ("Tab", "From the viewport, moves focus to the newest toast, then through its buttons and the toasts after it."),
        ("Shift+Tab", "Moves focus to the previous toast or button."),
        ("Enter", "Activates the focused action or close button."),
        ("Space", "Activates the focused action or close button."),
        ("Esc", "When focus is on a toast or inside it, closes that toast."),
    ],
    demos: &[
        ("animated", "Animated", "A toast arrives with a soft spring and blur. Its loading icon gives way to the outcome and a countdown pauses while you hover or focus the toast."),
        ("types", "Types", "Five buttons, Default, Success, Info, Warning and Error, each adding a toast with a one-line description, and all but Default with the matching type, which picks the icon. The error toast also sets `high_priority`, so it's announced at once instead of waiting its turn. Use a typed toast when the outcome matters, and keep the words specific, since the icon alone doesn't say what happened."),
        ("promise", "Promise", "Both actions start with a loading toast. Two seconds later, `toast::update` replaces it with the result. Choose Create Event to see a successful request or Simulate Failure to see an error."),
    ],
    demo_source: include_str!("toast.rs"),
    render,
    api: &[
        ("Toaster", &[]),
        (
            "ToastOptions",
            &[
                ("title", "Option<String>", "None", "The toast's name."),
                ("description", "Option<String>", "None", "The line under the title."),
                ("kind", "ToastType", "Default", "`Success`, `Info`, `Warning`, `Error` or `Loading`."),
                ("high_priority", "bool", "false", "An alertdialog, announced at once."),
                ("animated", "bool", "false", "Adds a spring-like entrance and animated content changes."),
                ("progress_bar", "bool", "false", "Shows the remaining dismissal time and pauses along with the timer."),
                ("action", "Option<ToastAction>", "None", "A button, given the toast's id."),
            ],
        ),
        (
            "toast::",
            &[
                ("add(options)", "u64", "—", "Shows a toast and returns its id."),
                ("update(id, options)", "()", "—", "Replaces its content in place."),
                ("close(id)", "()", "—", "Closes it now."),
            ],
        ),
    ],
};

demos!(hero, animated, types, promise);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Button
            variant=Variant::Outline
            on:click=|_| {
                toast::add(ToastOptions {
                    title: Some("Event created".into()),
                    description: Some("Sunday, December 3 at 9:00 AM".into()),
                    action: Some(ToastAction::new("Undo", toast::close)),
                    ..Default::default()
                });
            }
        >
            "Show Toast"
        </Button>
    }
}
// </hero>

// <types>
fn types() -> impl IntoView {
    let show = |kind: ToastType, text: &'static str| {
        move |_| {
            toast::add(ToastOptions { description: Some(text.into()), kind, high_priority: kind == ToastType::Error, ..Default::default() });
        }
    };
    view! {
        <div class="flex flex-wrap gap-2">
            <Button variant=Variant::Outline on:click=show(ToastType::Default, "Event has been created.")>"Default"</Button>
            <Button variant=Variant::Outline on:click=show(ToastType::Success, "Event has been created.")>"Success"</Button>
            <Button variant=Variant::Outline on:click=show(ToastType::Info, "Arrive 10 minutes before the event.")>"Info"</Button>
            <Button variant=Variant::Outline on:click=show(ToastType::Warning, "The event cannot start before 8:00 AM.")>"Warning"</Button>
            <Button variant=Variant::Outline on:click=show(ToastType::Error, "The event could not be created.")>"Error"</Button>
        </div>
    }
}
// </types>

// <promise>
fn promise() -> impl IntoView {
    let create = |kind: ToastType, result: &'static str| {
        move |_| {
            let id = toast::add(ToastOptions { title: Some("Creating event…".into()), kind: ToastType::Loading, ..Default::default() });
            set_timeout(
                move || toast::update(id, ToastOptions { title: Some(result.into()), kind, ..Default::default() }),
                std::time::Duration::from_secs(2),
            );
        }
    };
    view! {
        <div class="flex flex-wrap justify-center gap-2">
            <Button variant=Variant::Outline on:click=create(ToastType::Success, "Event created.")>"Create Event"</Button>
            <Button variant=Variant::Outline on:click=create(ToastType::Error, "Could not create event.")>"Simulate Failure"</Button>
        </div>
    }
}
// </promise>

// <animated>
fn animated() -> impl IntoView {
    let start = move |_| {
        let id = toast::add(ToastOptions { animated: true, kind: ToastType::Loading, title: Some("Saving changes…".to_string()), ..Default::default() });
        set_timeout(move || toast::update(id, ToastOptions { animated: true, progress_bar: true, kind: ToastType::Success, title: Some("Changes saved".to_string()), ..Default::default() }), std::time::Duration::from_millis(650));
    };
    view! {
        <div class="flex flex-wrap gap-2">
            <Button variant=Variant::Outline on:click=start>"Save changes"</Button>
            <Button variant=Variant::Outline on:click=move |_| {
                toast::add(ToastOptions { animated: true, progress_bar: true, title: Some("Event created".into()), ..Default::default() });
            }>"Show timed toast"</Button>
        </div>
    }
}
// </animated>
