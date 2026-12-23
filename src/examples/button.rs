//! Examples of Button: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, MAIL};
use crate::ui::button::{Button, Spinner, Variant};
use crate::ui::kbd::Kbd;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "button",
    title: "Button",
    summary: "The button in each of five variants: plain, with an icon before or after, a count, a key hint, a spinner, and rounded ends.",
    examples: &[
        ("button-with-count-destructive", "Button with Count Destructive", "Destructive", "A count beside the label, for an action that covers several things, on the destructive button, for delete and anything hard to undo."),
        ("button-with-kbd-destructive", "Button with Kbd Destructive", "Destructive", "The shortcut beside the label, for an action people will learn the keys of, on the destructive button, for delete and anything hard to undo."),
        ("button-with-left-icon-destructive", "Button with Left Icon Destructive", "Destructive", "An icon before the label, on the destructive button, for delete and anything hard to undo."),
        ("button-with-right-icon-destructive", "Button with Right Icon Destructive", "Destructive", "An arrow after the label, for an action that leads on to a next step, on the destructive button, for delete and anything hard to undo."),
        ("button-with-text-destructive", "Button with Text Destructive", "Destructive", "Nothing but a label, on the destructive button, for delete and anything hard to undo."),
        ("loading-button-destructive", "Loading Button Destructive", "Destructive", "Disabled, with a spinner before the label, so the same request can't be sent twice, on the destructive button, for delete and anything hard to undo."),
        ("rounded-button-destructive", "Rounded Button Destructive", "Destructive", "Fully rounded ends, to match other pills on the page, on the destructive button, for delete and anything hard to undo."),
        ("button-with-count-link", "Button with Count Link", "Link", "A count beside the label, for an action that covers several things, on the link button, which reads as a link and stays quiet."),
        ("button-with-kbd-link", "Button with Kbd Link", "Link", "The shortcut beside the label, for an action people will learn the keys of, on the link button, which reads as a link and stays quiet."),
        ("button-with-left-icon-link", "Button with Left Icon Link", "Link", "An icon before the label, on the link button, which reads as a link and stays quiet."),
        ("button-with-right-icon-link", "Button with Right Icon Link", "Link", "An arrow after the label, for an action that leads on to a next step, on the link button, which reads as a link and stays quiet."),
        ("button-with-text-link", "Button with Text Link", "Link", "Nothing but a label, on the link button, which reads as a link and stays quiet."),
        ("loading-button-link", "Loading Button Link", "Link", "Disabled, with a spinner before the label, so the same request can't be sent twice, on the link button, which reads as a link and stays quiet."),
        ("rounded-button-link", "Rounded Button Link", "Link", "Fully rounded ends, to match other pills on the page, on the link button, which reads as a link and stays quiet."),
        ("button-with-count-outline", "Button with Count Outline", "Outline", "A count beside the label, for an action that covers several things, on the outline button, for the action beside the main one."),
        ("button-with-kbd-outline", "Button with Kbd Outline", "Outline", "The shortcut beside the label, for an action people will learn the keys of, on the outline button, for the action beside the main one."),
        ("button-with-left-icon-outline", "Button with Left Icon Outline", "Outline", "An icon before the label, on the outline button, for the action beside the main one."),
        ("button-with-right-icon-outline", "Button with Right Icon Outline", "Outline", "An arrow after the label, for an action that leads on to a next step, on the outline button, for the action beside the main one."),
        ("button-with-text-outline", "Button with Text Outline", "Outline", "Nothing but a label, on the outline button, for the action beside the main one."),
        ("loading-button-outline", "Loading Button Outline", "Outline", "Disabled, with a spinner before the label, so the same request can't be sent twice, on the outline button, for the action beside the main one."),
        ("rounded-button-outline", "Rounded Button Outline", "Outline", "Fully rounded ends, to match other pills on the page, on the outline button, for the action beside the main one."),
        ("button-with-count-secondary", "Button with Count Secondary", "Secondary", "A count beside the label, for an action that covers several things, on the secondary button, a muted fill for an action that helps."),
        ("button-with-kbd-secondary", "Button with Kbd Secondary", "Secondary", "The shortcut beside the label, for an action people will learn the keys of, on the secondary button, a muted fill for an action that helps."),
        ("button-with-left-icon-secondary", "Button with Left Icon Secondary", "Secondary", "An icon before the label, on the secondary button, a muted fill for an action that helps."),
        ("button-with-right-icon-secondary", "Button with Right Icon Secondary", "Secondary", "An arrow after the label, for an action that leads on to a next step, on the secondary button, a muted fill for an action that helps."),
        ("button-with-text-secondary", "Button with Text Secondary", "Secondary", "Nothing but a label, on the secondary button, a muted fill for an action that helps."),
        ("loading-button-secondary", "Loading Button Secondary", "Secondary", "Disabled, with a spinner before the label, so the same request can't be sent twice, on the secondary button, a muted fill for an action that helps."),
        ("rounded-button-secondary", "Rounded Button Secondary", "Secondary", "Fully rounded ends, to match other pills on the page, on the secondary button, a muted fill for an action that helps."),
        ("button-with-count-standard", "Button with Count Standard", "Standard", "A count beside the label, for an action that covers several things, on the filled button, for the one action you want taken."),
        ("button-with-kbd-standard", "Button with Kbd Standard", "Standard", "The shortcut beside the label, for an action people will learn the keys of, on the filled button, for the one action you want taken."),
        ("button-with-left-icon-standard", "Button with Left Icon Standard", "Standard", "An icon before the label, on the filled button, for the one action you want taken."),
        ("button-with-right-icon-standard", "Button with Right Icon Standard", "Standard", "An arrow after the label, for an action that leads on to a next step, on the filled button, for the one action you want taken."),
        ("button-with-text-standard", "Button with Text Standard", "Standard", "Nothing but a label, on the filled button, for the one action you want taken."),
        ("loading-button-standard", "Loading Button Standard", "Standard", "Disabled, with a spinner before the label, so the same request can't be sent twice, on the filled button, for the one action you want taken."),
        ("rounded-button-standard", "Rounded Button Standard", "Standard", "Fully rounded ends, to match other pills on the page, on the filled button, for the one action you want taken."),
    ],
    source: include_str!("button.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "button-with-count-destructive" => button_with_count_destructive().into_any(),
        "button-with-kbd-destructive" => button_with_kbd_destructive().into_any(),
        "button-with-left-icon-destructive" => button_with_left_icon_destructive().into_any(),
        "button-with-right-icon-destructive" => button_with_right_icon_destructive().into_any(),
        "button-with-text-destructive" => button_with_text_destructive().into_any(),
        "loading-button-destructive" => loading_button_destructive().into_any(),
        "rounded-button-destructive" => rounded_button_destructive().into_any(),
        "button-with-count-link" => button_with_count_link().into_any(),
        "button-with-kbd-link" => button_with_kbd_link().into_any(),
        "button-with-left-icon-link" => button_with_left_icon_link().into_any(),
        "button-with-right-icon-link" => button_with_right_icon_link().into_any(),
        "button-with-text-link" => button_with_text_link().into_any(),
        "loading-button-link" => loading_button_link().into_any(),
        "rounded-button-link" => rounded_button_link().into_any(),
        "button-with-count-outline" => button_with_count_outline().into_any(),
        "button-with-kbd-outline" => button_with_kbd_outline().into_any(),
        "button-with-left-icon-outline" => button_with_left_icon_outline().into_any(),
        "button-with-right-icon-outline" => button_with_right_icon_outline().into_any(),
        "button-with-text-outline" => button_with_text_outline().into_any(),
        "loading-button-outline" => loading_button_outline().into_any(),
        "rounded-button-outline" => rounded_button_outline().into_any(),
        "button-with-count-secondary" => button_with_count_secondary().into_any(),
        "button-with-kbd-secondary" => button_with_kbd_secondary().into_any(),
        "button-with-left-icon-secondary" => button_with_left_icon_secondary().into_any(),
        "button-with-right-icon-secondary" => button_with_right_icon_secondary().into_any(),
        "button-with-text-secondary" => button_with_text_secondary().into_any(),
        "loading-button-secondary" => loading_button_secondary().into_any(),
        "rounded-button-secondary" => rounded_button_secondary().into_any(),
        "button-with-count-standard" => button_with_count_standard().into_any(),
        "button-with-kbd-standard" => button_with_kbd_standard().into_any(),
        "button-with-left-icon-standard" => button_with_left_icon_standard().into_any(),
        "button-with-right-icon-standard" => button_with_right_icon_standard().into_any(),
        "button-with-text-standard" => button_with_text_standard().into_any(),
        "loading-button-standard" => loading_button_standard().into_any(),
        "rounded-button-standard" => rounded_button_standard().into_any(),
        _ => ().into_any(),
    }
}

// <button-with-count-destructive>
fn button_with_count_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive>
            "Button"
            <span class="rounded-full bg-current/15 px-1.5 text-xs tabular-nums">"3"</span>
        </Button>
    }
}
// </button-with-count-destructive>

// <button-with-kbd-destructive>
fn button_with_kbd_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive>
            "Button"
            <Kbd class="bg-current/15 text-current">"⌘K"</Kbd>
        </Button>
    }
}
// </button-with-kbd-destructive>

// <button-with-left-icon-destructive>
fn button_with_left_icon_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive>
            <Icon d=MAIL attr:data-icon="inline-start" />
            "Button"
        </Button>
    }
}
// </button-with-left-icon-destructive>

// <button-with-right-icon-destructive>
fn button_with_right_icon_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive>
            "Button"
            <Icon d=ARROW_RIGHT attr:data-icon="inline-end" />
        </Button>
    }
}
// </button-with-right-icon-destructive>

// <button-with-text-destructive>
fn button_with_text_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive>"Delete"</Button>
    }
}
// </button-with-text-destructive>

// <loading-button-destructive>
fn loading_button_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive disabled=true>
            <Spinner />
            "Loading"
        </Button>
    }
}
// </loading-button-destructive>

// <rounded-button-destructive>
fn rounded_button_destructive() -> impl IntoView {
    view! {
        <Button variant=Variant::Destructive pill=true>"Button"</Button>
    }
}
// </rounded-button-destructive>

// <button-with-count-link>
fn button_with_count_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link>
            "Button"
            <span class="rounded-full bg-current/15 px-1.5 text-xs tabular-nums">"3"</span>
        </Button>
    }
}
// </button-with-count-link>

// <button-with-kbd-link>
fn button_with_kbd_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link>
            "Button"
            <Kbd class="bg-current/15 text-current">"⌘K"</Kbd>
        </Button>
    }
}
// </button-with-kbd-link>

// <button-with-left-icon-link>
fn button_with_left_icon_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link>
            <Icon d=MAIL attr:data-icon="inline-start" />
            "Button"
        </Button>
    }
}
// </button-with-left-icon-link>

// <button-with-right-icon-link>
fn button_with_right_icon_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link>
            "Button"
            <Icon d=ARROW_RIGHT attr:data-icon="inline-end" />
        </Button>
    }
}
// </button-with-right-icon-link>

// <button-with-text-link>
fn button_with_text_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link>"Learn More"</Button>
    }
}
// </button-with-text-link>

// <loading-button-link>
fn loading_button_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link disabled=true>
            <Spinner />
            "Loading"
        </Button>
    }
}
// </loading-button-link>

// <rounded-button-link>
fn rounded_button_link() -> impl IntoView {
    view! {
        <Button variant=Variant::Link pill=true>"Button"</Button>
    }
}
// </rounded-button-link>

// <button-with-count-outline>
fn button_with_count_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>
            "Button"
            <span class="rounded-full bg-current/15 px-1.5 text-xs tabular-nums">"3"</span>
        </Button>
    }
}
// </button-with-count-outline>

// <button-with-kbd-outline>
fn button_with_kbd_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>
            "Button"
            <Kbd class="bg-current/15 text-current">"⌘K"</Kbd>
        </Button>
    }
}
// </button-with-kbd-outline>

// <button-with-left-icon-outline>
fn button_with_left_icon_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>
            <Icon d=MAIL attr:data-icon="inline-start" />
            "Button"
        </Button>
    }
}
// </button-with-left-icon-outline>

// <button-with-right-icon-outline>
fn button_with_right_icon_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>
            "Button"
            <Icon d=ARROW_RIGHT attr:data-icon="inline-end" />
        </Button>
    }
}
// </button-with-right-icon-outline>

// <button-with-text-outline>
fn button_with_text_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>"Cancel"</Button>
    }
}
// </button-with-text-outline>

// <loading-button-outline>
fn loading_button_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline disabled=true>
            <Spinner />
            "Loading"
        </Button>
    }
}
// </loading-button-outline>

// <rounded-button-outline>
fn rounded_button_outline() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline pill=true>"Button"</Button>
    }
}
// </rounded-button-outline>

// <button-with-count-secondary>
fn button_with_count_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary>
            "Button"
            <span class="rounded-full bg-current/15 px-1.5 text-xs tabular-nums">"3"</span>
        </Button>
    }
}
// </button-with-count-secondary>

// <button-with-kbd-secondary>
fn button_with_kbd_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary>
            "Button"
            <Kbd class="bg-current/15 text-current">"⌘K"</Kbd>
        </Button>
    }
}
// </button-with-kbd-secondary>

// <button-with-left-icon-secondary>
fn button_with_left_icon_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary>
            <Icon d=MAIL attr:data-icon="inline-start" />
            "Button"
        </Button>
    }
}
// </button-with-left-icon-secondary>

// <button-with-right-icon-secondary>
fn button_with_right_icon_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary>
            "Button"
            <Icon d=ARROW_RIGHT attr:data-icon="inline-end" />
        </Button>
    }
}
// </button-with-right-icon-secondary>

// <button-with-text-secondary>
fn button_with_text_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary>"Save Draft"</Button>
    }
}
// </button-with-text-secondary>

// <loading-button-secondary>
fn loading_button_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary disabled=true>
            <Spinner />
            "Loading"
        </Button>
    }
}
// </loading-button-secondary>

// <rounded-button-secondary>
fn rounded_button_secondary() -> impl IntoView {
    view! {
        <Button variant=Variant::Secondary pill=true>"Button"</Button>
    }
}
// </rounded-button-secondary>

// <button-with-count-standard>
fn button_with_count_standard() -> impl IntoView {
    view! {
        <Button>
            "Button"
            <span class="rounded-full bg-current/15 px-1.5 text-xs tabular-nums">"3"</span>
        </Button>
    }
}
// </button-with-count-standard>

// <button-with-kbd-standard>
fn button_with_kbd_standard() -> impl IntoView {
    view! {
        <Button>
            "Button"
            <Kbd class="bg-current/15 text-current">"⌘K"</Kbd>
        </Button>
    }
}
// </button-with-kbd-standard>

// <button-with-left-icon-standard>
fn button_with_left_icon_standard() -> impl IntoView {
    view! {
        <Button>
            <Icon d=MAIL attr:data-icon="inline-start" />
            "Button"
        </Button>
    }
}
// </button-with-left-icon-standard>

// <button-with-right-icon-standard>
fn button_with_right_icon_standard() -> impl IntoView {
    view! {
        <Button>
            "Button"
            <Icon d=ARROW_RIGHT attr:data-icon="inline-end" />
        </Button>
    }
}
// </button-with-right-icon-standard>

// <button-with-text-standard>
fn button_with_text_standard() -> impl IntoView {
    view! {
        <Button>"Continue"</Button>
    }
}
// </button-with-text-standard>

// <loading-button-standard>
fn loading_button_standard() -> impl IntoView {
    view! {
        <Button disabled=true>
            <Spinner />
            "Loading"
        </Button>
    }
}
// </loading-button-standard>

// <rounded-button-standard>
fn rounded_button_standard() -> impl IntoView {
    view! {
        <Button pill=true>"Button"</Button>
    }
}
// </rounded-button-standard>
