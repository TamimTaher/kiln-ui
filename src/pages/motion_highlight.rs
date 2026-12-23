use crate::site::Doc;
use crate::ui::icon::Icon;
use crate::ui::motion_highlight::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "motion-highlight",
    group: "Effects",
    title: "Motion Highlight",
    icon: crate::icons::NAV_MOTION_HIGHLIGHT,
    summary: "One background that slides to the hovered or chosen item and takes its size, in a row, a list or a grid, moved by CSS alone.",
    intro: "Motion Highlight puts one background behind a set of items and slides it to the item under the pointer, or to the chosen one, resizing to fit that item as it goes. Put it behind nav links, the rows of a menu or a grid of cards, where giving each item its own hover color would flicker from one to the next. It only draws: for a short row where exactly one option is picked, use a Segment Group, and use Tabs when each option shows its own panel.",
    file: "src/ui/motion_highlight.rs",
    source: include_str!("../ui/motion_highlight.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::motion_highlight::*;

// Each item wraps one element and needs a value. That element takes
// data-highlighted while the highlight is behind it and data-active while
// it's the chosen one, so data-highlighted:text-foreground darkens its text.
view! {
    <MotionHighlight hover=true>
        <MotionHighlightItem value="home">
            <button type="button">"Home"</button>
        </MotionHighlightItem>
        <MotionHighlightItem value="about">
            <button type="button">"About"</button>
        </MotionHighlightItem>
    </MotionHighlight>
}"#,
    a11y: "The highlight is a span with aria-hidden, and the component adds no role, state or keys of its own. Tab moves through the items as the buttons and links they are, and with `hover` the highlight follows keyboard focus just as it follows the pointer. Only the highlight shows which item is chosen, so tell screen readers yourself: aria-pressed on toggle buttons, as the Tabs demo does, or aria-current on the link to the current page, as the nav above does.",
    keys: &[],
    demos: &[
        ("tabs", "Tabs", "A Day, Week, Month and Year range picker without `hover`, so the highlight only marks the chosen range and moves when another is clicked. `highlight_class` turns it into a raised pill on a muted track, each button sets aria-pressed, and a line below reads Revenue by week. Use it for a view switch whose value drives something else on the page."),
        ("list", "List", "Five actions in a popover-style column, Rename to Move to trash, each with its shortcut. With `hover` on, the highlight follows the pointer and keyboard focus down the rows, and since every row is as wide as the next, only its vertical place changes. A click also makes a row the chosen one, so the highlight rests there once the pointer leaves."),
        ("cards", "Cards", "Four guide links, Getting started, Theming, Blocks and Components, in two columns from the small breakpoint up. The highlight crosses rows and columns and takes each card's size, which a sliding underline can't do. Keep each card one link, as here, so the highlight covers exactly what a click opens."),
    ],
    demo_source: include_str!("motion_highlight.rs"),
    render,
    api: &[
        (
            "MotionHighlight",
            &[
                ("value", "Option<RwSignal<String>>", "None", "The chosen item's value; pass a signal to read or set it."),
                ("default_value", "Option<String>", "None", "The item chosen at first, when `value` isn't given."),
                ("on_value_change", "Option<Callback<String>>", "None", "Called with an item's value when it's clicked."),
                ("highlight_class", "String", "\"\"", "Classes for the highlight (rounded-[8px] bg-muted by default)."),
                ("hover", "bool", "false", "Whether the highlight follows the pointer and keyboard focus."),
                ("class", "String", "\"\"", "Extra classes for the root."),
                ("--motion-highlight-x / -y", "CSS variable", "—", "The highlight's place, set from its item."),
                ("--motion-highlight-width / -height", "CSS variable", "—", "The highlight's size, set from its item."),
            ],
        ),
        (
            "MotionHighlightItem",
            &[
                ("value", "String", "—", "The item's value: the root's `value` once it's chosen."),
                ("disabled", "bool", "false", "Skips the item: it's never highlighted or chosen."),
                ("data-value / data-active / data-highlighted / data-disabled", "attribute", "—", "Set on the element inside, for styling."),
            ],
        ),
    ],
};

demos!(hero, tabs, list, cards);

// <hero>
fn hero() -> impl IntoView {
    // Stands in for the current route, such as the path from your router.
    let current = RwSignal::new("#home".to_string());
    let links = [("#home", "Home"), ("#about", "About"), ("#projects", "Projects"), ("#contact", "Contact")];
    view! {
        <MotionHighlight hover=true value=current>
            <nav aria-label="Main" class="flex flex-wrap justify-center gap-2">
                {links
                    .map(|(href, label)| view! {
                        <MotionHighlightItem value=href>
                            <a
                                aria-current=move || current.with(|c| c == href).then_some("page")
                                class="rounded-[8px] px-4 py-2 text-sm font-medium text-muted-foreground outline-none transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 data-active:text-foreground data-highlighted:text-foreground motion-reduce:transition-none"
                                href=href
                            >
                                {label}
                            </a>
                        </MotionHighlightItem>
                    })
                    .collect_view()}
            </nav>
        </MotionHighlight>
    }
}
// </hero>

// <tabs>
fn tabs() -> impl IntoView {
    let range = RwSignal::new("Week".to_string());
    view! {
        <div class="flex flex-col items-center gap-4">
            <MotionHighlight class="inline-flex rounded-[10px] bg-muted p-1" highlight_class="rounded-[8px] bg-background shadow-sm" value=range>
                <fieldset aria-label="Range" class="m-0 flex min-w-0 gap-1 border-0 p-0">
                    {["Day", "Week", "Month", "Year"]
                        .map(|item| view! {
                            <MotionHighlightItem value=item>
                                <button
                                    type="button"
                                    aria-pressed=move || range.with(|r| r == item).to_string()
                                    class="rounded-[8px] px-3 py-1.5 text-sm font-medium text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 data-active:text-foreground motion-reduce:transition-none"
                                >
                                    {item}
                                </button>
                            </MotionHighlightItem>
                        })
                        .collect_view()}
                </fieldset>
            </MotionHighlight>
            <p aria-live="polite" class="text-sm text-muted-foreground">{move || format!("Revenue by {}", range.get().to_lowercase())}</p>
        </div>
    }
}
// </tabs>

// <list>
fn list() -> impl IntoView {
    use crate::icons::{COPY, PENCIL, SHARE, STAR, TRASH};
    let actions = [(PENCIL, "⌘E", "Rename"), (COPY, "⌘D", "Duplicate"), (STAR, "⌘S", "Add to favorites"), (SHARE, "⌘⇧S", "Share"), (TRASH, "⌫", "Move to trash")];
    view! {
        <MotionHighlight class="w-64 rounded-[14px] border bg-card p-1 text-foreground shadow-md" highlight_class="rounded-[10px] bg-muted" hover=true>
            <div class="flex flex-col">
                {actions
                    .map(|(icon, keys, label)| view! {
                        <MotionHighlightItem value=label>
                            <button type="button" class="flex items-center gap-2 rounded-[10px] px-2.5 py-2 text-start text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50">
                                <span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                                <span class="flex-1">{label}</span>
                                <kbd class="font-sans text-xs text-muted-foreground" dir="ltr">{keys}</kbd>
                            </button>
                        </MotionHighlightItem>
                    })
                    .collect_view()}
            </div>
        </MotionHighlight>
    }
}
// </list>

// <cards>
fn cards() -> impl IntoView {
    use crate::icons::{BLOCKS, BOOK_OPEN, LAYOUT_TEMPLATE, PALETTE};
    let guides = [
        (BOOK_OPEN, "Getting started", "Install the CLI and add your first component."),
        (PALETTE, "Theming", "Colors, radius and fonts as CSS variables."),
        (LAYOUT_TEMPLATE, "Blocks", "Sections to stack into a landing page."),
        (BLOCKS, "Components", "Every part, its props and its data attributes."),
    ];
    view! {
        <MotionHighlight class="grid w-full max-w-lg gap-2 sm:grid-cols-2" highlight_class="rounded-[14px] bg-muted" hover=true>
            {guides
                .map(|(icon, title, description)| view! {
                    <MotionHighlightItem value=title>
                        <a class="flex flex-col gap-1 rounded-[14px] p-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50" href=format!("#{}", title.to_lowercase().replace(' ', "-"))>
                            <span class="mb-1 flex [&_svg]:size-5"><Icon d=icon /></span>
                            <span class="text-sm font-medium">{title}</span>
                            <span class="text-sm text-muted-foreground">{description}</span>
                        </a>
                    </MotionHighlightItem>
                })
                .collect_view()}
        </MotionHighlight>
    }
}
// </cards>
