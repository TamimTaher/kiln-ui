use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::sonner::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sonner",
    group: "Feedback",
    title: "Sonner",
    icon: crate::icons::BELL,
    summary: "Sonner-style toasts: mount one Toaster, then call toast() from any handler for saves, errors, loading work and an Undo button.",
    intro: "Sonner shows a short notice in a corner of the screen, such as Draft saved or Upload failed, and clears it after four seconds. You mount one Toaster near the root and call `toast()` from any handler, with no context or state of your own. This file carries Sonner's stacking styles with your theme's colors and Lucide icons. For a toast you lay out from parts yourself, use Toast. When the message must stay until someone acts on it, use an Alert Dialog.",
    file: "src/ui/sonner.rs",
    source: include_str!("../ui/sonner.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::sonner::*;

// Once, near the root:
view! { <Toaster /> }

// Then from any handler:
toast("Event has been created");"#,
    a11y: "Toaster renders a section named Notifications alt+T that is a polite live region, so a screen reader reads each new toast without focus leaving what someone is doing. Each toast is a focusable list item, and its timer, four seconds by default, pauses while the pointer is over the stack, while the tab is hidden, and while the stack is expanded with Alt+T. Under reduced motion, the slide and fade are dropped, and the loading toast's ring holds still. A toast leaves on its own, so never make its button the only way to do something, and give a toast with an action a longer duration.",
    keys: &[
        ("Alt+T", "Expands the stack of toasts, moves focus into it and pauses their timers."),
        ("Tab", "Moves focus to the next toast or button in the stack."),
        ("Shift+Tab", "Moves focus to the previous toast or button in the stack."),
        ("Enter", "Activates the focused action button."),
        ("Space", "Activates the focused action button."),
        ("Esc", "While focus is in the stack, collapses it again. The toasts stay until their timers run out."),
    ],
    demos: &[
        ("types", "Types", "Six buttons: Default, Success, Info, Warning, Error and Promise. The first five call `toast`, `toast::success`, `toast::info`, `toast::warning` and `toast::error`, and each typed one adds the icon for that outcome. Promise shows a `toast::loading` toast reading Loading... for two seconds, then turns the same toast into Event has been created with its `success` method. Pick the helper that matches what happened, so the icon agrees with the words."),
        ("description", "Description", "One toast, Event has been created, with a description under it, Monday, January 3rd at 6:00pm. The title states the outcome, and the description carries the detail someone might want on a second look. Keep the title to a few words, since the description sits under it in quieter text and wraps on its own."),
        ("position", "Position", "Six buttons, one per spot: top left, top center, top right, bottom left, bottom center and bottom right. Each sets `position` on that toast, and the Toaster opens a separate stack there while other toasts stay where it puts them. Set `position` on Toaster when every toast should share one place, and per toast only for the odd one out."),
        ("action", "Action", "Archive conversation shows Conversation archived with an Undo button, and pressing Undo closes that toast and confirms with Conversation restored. The toast sets its duration to 10 seconds, enough to read it and reach Undo with Alt+T and Tab. Give a toast that offers to reverse something a stay this long, and keep another way to undo it on the page."),
    ],
    demo_source: include_str!("sonner.rs"),
    render,
    api: &[
        ("Toaster", &[("position", "ToastPosition", "BottomRight", "Where the stack sits."), ("visible_toasts", "usize", "3", "How many show in the stack at once.")]),
        (
            "toast(title)",
            &[
                (".description(text)", "ToastHandle", "—", "A quieter line under the title."),
                (".action(label, f)", "ToastHandle", "—", "A button that runs `f` and closes the toast."),
                (".duration(ms)", "ToastHandle", "4000", "How long it stays."),
                (".position(position)", "ToastHandle", "—", "Its own corner."),
                (".success(title) / .error(title)", "ToastHandle", "—", "Resolve a loading toast."),
                (".dismiss()", "()", "—", "Close it now."),
            ],
        ),
        ("toast::success / info / warning / error / loading", &[("title", "impl Into<String>", "—", "Shows a toast with that outcome's icon.")]),
    ],
};

demos!(hero, types, description, position, action);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Toaster />
        <Button
            variant=Variant::Outline
            on:click=|_| {
                toast("Event has been created").description("Sunday, December 03, 2023 at 9:00 AM").action("Undo", || {});
            }
        >
            "Show Toast"
        </Button>
    }
}
// </hero>

// <types>
fn types() -> impl IntoView {
    let promise = |_| {
        let pending = toast::loading("Loading...");
        set_timeout(move || { pending.success("Event has been created"); }, std::time::Duration::from_secs(2));
    };
    view! {
        <Toaster />
        <div class="flex min-w-0 max-w-full flex-wrap justify-center gap-2">
            <Button variant=Variant::Outline on:click=|_| { toast("Event has been created"); }>"Default"</Button>
            <Button variant=Variant::Outline on:click=|_| { toast::success("Event has been created"); }>"Success"</Button>
            <Button variant=Variant::Outline on:click=|_| { toast::info("Be at the area 10 minutes before the event time"); }>"Info"</Button>
            <Button variant=Variant::Outline on:click=|_| { toast::warning("Event start time cannot be earlier than 8am"); }>"Warning"</Button>
            <Button variant=Variant::Outline on:click=|_| { toast::error("Event has not been created"); }>"Error"</Button>
            <Button variant=Variant::Outline on:click=promise>"Promise"</Button>
        </div>
    }
}
// </types>

// <description>
fn description() -> impl IntoView {
    view! {
        <Toaster />
        <Button
            class="w-fit"
            variant=Variant::Outline
            on:click=|_| { toast("Event has been created").description("Monday, January 3rd at 6:00pm"); }
        >
            "Show Toast"
        </Button>
    }
}
// </description>

// <position>
fn position() -> impl IntoView {
    let positions = [
        ("Top Left", ToastPosition::TopLeft),
        ("Top Center", ToastPosition::TopCenter),
        ("Top Right", ToastPosition::TopRight),
        ("Bottom Left", ToastPosition::BottomLeft),
        ("Bottom Center", ToastPosition::BottomCenter),
        ("Bottom Right", ToastPosition::BottomRight),
    ];
    view! {
        <Toaster />
        <div class="flex min-w-0 max-w-full flex-wrap justify-center gap-2">
            {positions
                .map(|(label, at)| {
                    view! {
                        <Button variant=Variant::Outline on:click=move |_| { toast("Event has been created").position(at); }>
                            {label}
                        </Button>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </position>

// <action>
fn action() -> impl IntoView {
    view! {
        <Toaster />
        <Button
            variant=Variant::Outline
            on:click=|_| {
                toast("Conversation archived")
                    .action("Undo", || { toast::success("Conversation restored"); })
                    .duration(10_000);
            }
        >
            "Archive conversation"
        </Button>
    }
}
// </action>
