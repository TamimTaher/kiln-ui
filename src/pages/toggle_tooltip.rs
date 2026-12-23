use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::toggle_tooltip::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "toggle-tooltip",
    group: "Buttons",
    title: "Toggle Tooltip",
    icon: crate::icons::NAV_TOOLTIP,
    summary: "A tooltip that opens on click or tap instead of hover, so it works on touch screens, and stays open until dismissed.",
    intro: "It is an info note behind a button. Clicking or tapping the button opens it, and it stays until the button is pressed again, something else is clicked, or Escape is pressed. Because it stays open, it can hold a link. The browser does the work: the Popover API opens and closes the note and CSS anchor positioning places it, so the component ships no JavaScript of its own. Keep the note to a sentence or two.",
    file: "src/ui/toggle_tooltip.rs",
    source: include_str!("../ui/toggle_tooltip.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::toggle_tooltip::{Side, ToggleTooltip};

view! {
    <ToggleTooltip label="More information" side=Side::Right>
        "Opens on click or tap."
    </ToggleTooltip>
}"#,
    a11y: "The trigger is a real button, and the browser reports to assistive technology whether its note is open. `label` is required and names both the button and the note, so say what the note explains, such as Info about Sales, not just Info. The note sits right after its button in the tab order, so a link inside it is one Tab away. It relies on the Popover API and CSS anchor positioning, which current versions of Chrome, Edge, Safari and Firefox support. In an older browser without anchor positioning the note still opens, but in the middle of the screen.",
    keys: &[
        ("Enter", "On the button, opens the note, or closes it when open."),
        ("Space", "On the button, opens the note, or closes it when open."),
        ("Tab", "Moves into the open note when it holds a link."),
        ("Escape", "Closes the note."),
    ],
    demos: &[
        ("info_icon", "Info icon", "Three figures, New Users, Sales and Revenue, each with an outline info button beside its label that opens one sentence about that number. Every button gets its own `label`, since an icon alone does not say which figure it explains. Use it for definitions that would clutter a dashboard row."),
        ("side", "Side", "Four buttons, left, top, bottom and right, each opening its note on that side through `side`. The default is `Top`. If a side has no room, the note flips to the opposite one. `trigger` swaps the info icon for your own content."),
        ("with_link", "With link", "An info button whose note holds a sentence with a real link in it. The note stays open, so the link is in reach by touch and by keyboard. Keep it to a link or two."),
        ("from_outside", "Opened from outside", "The Seats label has an info button, and the How are seats counted? button under it, styled as a link, opens the same note. Give the note an `id`, then any other control can open it with `attr:popovertarget` set to that id."),
    ],
    demo_source: include_str!("toggle_tooltip.rs"),
    render,
    api: &[(
        "ToggleTooltip",
        &[
            ("label", "String", "required", "What the note explains. Names the button and the note for screen readers."),
            ("side", "Side", "Side::Top", "`Top`, `Bottom`, `Left` or `Right`. Flips when there is no room."),
            ("trigger", "Option<ViewFn>", "info icon", "What the button shows, as a closure returning a view."),
            ("variant", "Variant", "Variant::Outline", "Any `Button` variant, for the trigger."),
            ("size", "Size", "Size::Icon", "Any `Button` size, for the trigger."),
            ("id", "Option<String>", "generated", "Set it to open the note from another control."),
            ("class", "String", "\"\"", "Extra classes for the note."),
            ("children", "Children", "required", "The note's content."),
        ],
    )],
};

demos!(hero, info_icon, side, with_link, from_outside);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ToggleTooltip label="More information">
            "Opens on click or tap. Closes on a second click, a click elsewhere, or Escape."
        </ToggleTooltip>
    }
}
// </hero>

// <info_icon>
fn info_icon() -> impl IntoView {
    let figures = [
        ("New Users", "234", "People who signed up this month."),
        ("Sales", "£12,340", "Money taken from product sales."),
        ("Revenue", "£4,890", "What is left after refunds and fees."),
    ];
    view! {
        <dl class="grid w-full max-w-xs gap-3">
            {figures
                .into_iter()
                .map(|(name, value, note)| {
                    view! {
                        <div class="flex items-center justify-between gap-4">
                            <dt class="inline-flex items-center gap-1.5 text-sm text-muted-foreground">
                                {name}
                                <ToggleTooltip label=format!("Info about {name}") size=Size::Md>
                                    {note}
                                </ToggleTooltip>
                            </dt>
                            <dd class="text-sm font-medium">{value}</dd>
                        </div>
                    }
                })
                .collect_view()}
        </dl>
    }
}
// </info_icon>

// <side>
fn side() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ToggleTooltip label="Info on left" side=Side::Left size=Size::Md trigger=|| "Left">
                "Info on left"
            </ToggleTooltip>
            <ToggleTooltip label="Info on top" side=Side::Top size=Size::Md trigger=|| "Top">
                "Info on top"
            </ToggleTooltip>
            <ToggleTooltip label="Info on bottom" side=Side::Bottom size=Size::Md trigger=|| "Bottom">
                "Info on bottom"
            </ToggleTooltip>
            <ToggleTooltip label="Info on right" side=Side::Right size=Size::Md trigger=|| "Right">
                "Info on right"
            </ToggleTooltip>
        </div>
    }
}
// </side>

// <with_link>
fn with_link() -> impl IntoView {
    view! {
        <ToggleTooltip label="Learn more about this feature" size=Size::Md>
            "The note stays open, so it can hold interactive content like "
            <a href="/button-group">"this link"</a> "."
        </ToggleTooltip>
    }
}
// </with_link>

// <from_outside>
fn from_outside() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="flex items-center gap-1.5 text-sm font-medium">
                "Seats"
                <ToggleTooltip
                    id="seats-note"
                    label="Info about seats"
                    variant=Variant::Ghost
                    size=Size::IconXs
                >
                    "Every member who can sign in takes a seat. Guests are free."
                </ToggleTooltip>
            </div>
            <Button variant=Variant::Link size=Size::Sm attr:popovertarget="seats-note">
                "How are seats counted?"
            </Button>
        </div>
    }
}
// </from_outside>
