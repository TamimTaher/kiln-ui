use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::border_trace_button::BorderTraceButton;
use crate::ui::button::{Size, Variant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "border-trace-button",
    group: BUTTONS_SECTION,
    title: "Border Trace Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A light that runs around the button's border, lap after lap, to mark the one action on a page worth a second look.",
    intro: "A short streak of light travels along the border and fades behind itself, like a comet on a track. The button under it is an ordinary outline Button, so the label and the press behave as usual. Use one per view, on the action you most want noticed: start a trial, see what's new. The light is a conic gradient masked down to the border, turned by one CSS animation, so nothing re-renders. It's hidden with reduced motion and while the button is disabled.",
    file: "src/ui/border_trace_button.rs",
    source: include_str!("../ui/border_trace_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::border_trace_button::BorderTraceButton;

view! { <BorderTraceButton>"Start free trial"</BorderTraceButton> }"#,
    a11y: "The light is decoration and hidden from assistive tech: the button is announced and pressed as any Button. It never carries meaning on its own, so nothing is lost when reduced motion hides it.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("color", "Color", "`trace_color` takes any CSS color; the default is the primary color. Theme variables follow light and dark mode. Here the light runs in the accent color and in the destructive one."),
        ("duration", "Duration", "`duration` is one lap in milliseconds; the default is 3000. A quick lap reads as urgent, a slow one as calm. A longer button looks slower at the same duration, since the light has further to go."),
    ],
    demo_source: include_str!("border_trace_button.rs"),
    render,
    api: &[(
        "BorderTraceButton",
        &[
            ("trace_color", "Option<String>", "var(--primary)", "The light's color."),
            ("duration", "Option<u32>", "3000", "One lap, in milliseconds."),
            ("variant", "Variant", "Outline", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses and hides the light."),
        ],
    )],
};

demos!(hero, color, duration);

// <hero>
fn hero() -> impl IntoView {
    view! { <BorderTraceButton size=Size::Lg>"Start free trial"</BorderTraceButton> }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <BorderTraceButton trace_color="var(--accent)">"See what's new"</BorderTraceButton>
            <BorderTraceButton trace_color="var(--destructive)" variant=Variant::Secondary>"Live now"</BorderTraceButton>
        </div>
    }
}
// </color>

// <duration>
fn duration() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <BorderTraceButton duration=1500u32>"Quick"</BorderTraceButton>
            <BorderTraceButton duration=6000u32>"Slow and steady"</BorderTraceButton>
        </div>
    }
}
// </duration>
