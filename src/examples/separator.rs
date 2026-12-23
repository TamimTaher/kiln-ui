//! Examples of Separator: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::separator::{Separator, SeparatorOrientation};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "separator",
    title: "Separator",
    summary: "A line between things: across and upright, dashed, dotted, doubled, thick and faded, with more or less room around it, and with a word set into it.",
    examples: &[
        ("dashed-separator", "Dashed Separator", "Styled", "A dashed line, for a break that is softer than a rule."),
        ("separator-default-spacing", "Default Spacing", "Spacing", "A line with 16 pixels above and below it."),
        ("dotted-separator", "Dotted Separator", "Styled", "A dotted line between a subtotal and a total, lighter than a solid rule."),
        ("separator-double-line", "Double Line", "Styled", "Two lines close together, read as one double rule, as on a certificate."),
        ("gradient-separator", "Gradient Separator", "Styled", "A line that fades in from both ends."),
        ("horizontal-separator", "Horizontal Separator", "Basic", "A line between a heading with its tagline and the paragraph under them."),
        ("separator-in-navigation", "In Navigation", "Basic", "Upright lines between three links in a row."),
        ("inset-separator", "Inset Separator", "Spacing", "A line that stops short of both edges of the row."),
        ("separator-list", "List Separator", "Basic", "Lines between three rows of a name and a muted value."),
        ("separator-menu", "Menu Separator", "Basic", "Upright lines between three blocks, each a title over a short line."),
        ("separator-section-divider", "Section Divider", "Basic", "A line between two sections, each a heading and one line of supporting text."),
        ("separator-simple-line", "Simple Line", "Basic", "The separator by itself, as it comes."),
        ("thick-separator", "Thick Separator", "Styled", "A 4-pixel line, for a break between chapters."),
        ("separator-tight-spacing", "Tight Spacing", "Spacing", "A line with only 4 pixels on each side, for rows that belong together."),
        ("vertical-separator", "Vertical Separator", "Basic", "Upright lines between three words in a row of fixed height."),
        ("separator-wide-spacing", "Wide Spacing", "Spacing", "A line with 32 pixels on each side, between major parts of a page."),
        ("separator-with-margins", "With Margins", "Spacing", "The space belongs to the line itself, as a margin, so the parent needs no gap."),
        ("separator-with-text-center", "With Text Center", "With Text", "A word between two lines that share the rest of the row equally, as between two ways to sign in."),
        ("separator-with-text-left", "With Text Left", "With Text", "A label at the start of the row with a line running from it to the end."),
        ("separator-with-text-right", "With Text Right", "With Text", "A line that fills the row and stops at a link."),
    ],
    source: include_str!("separator.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dashed-separator" => dashed_separator().into_any(),
        "separator-default-spacing" => separator_default_spacing().into_any(),
        "dotted-separator" => dotted_separator().into_any(),
        "separator-double-line" => separator_double_line().into_any(),
        "gradient-separator" => gradient_separator().into_any(),
        "horizontal-separator" => horizontal_separator().into_any(),
        "separator-in-navigation" => separator_in_navigation().into_any(),
        "inset-separator" => inset_separator().into_any(),
        "separator-list" => separator_list().into_any(),
        "separator-menu" => separator_menu().into_any(),
        "separator-section-divider" => separator_section_divider().into_any(),
        "separator-simple-line" => separator_simple_line().into_any(),
        "thick-separator" => thick_separator().into_any(),
        "separator-tight-spacing" => separator_tight_spacing().into_any(),
        "vertical-separator" => vertical_separator().into_any(),
        "separator-wide-spacing" => separator_wide_spacing().into_any(),
        "separator-with-margins" => separator_with_margins().into_any(),
        "separator-with-text-center" => separator_with_text_center().into_any(),
        "separator-with-text-left" => separator_with_text_left().into_any(),
        "separator-with-text-right" => separator_with_text_right().into_any(),
        _ => ().into_any(),
    }
}

// <dashed-separator>
fn dashed_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Optional extras"</p>
            <Separator class="my-4 border-t border-dashed border-border bg-transparent" />
            <p>"Add-on services"</p>
        </div>
    }
}
// </dashed-separator>

// <separator-default-spacing>
fn separator_default_spacing() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Profile details"</p>
            <Separator class="my-4" />
            <p>"Notification preferences"</p>
        </div>
    }
}
// </separator-default-spacing>

// <dotted-separator>
fn dotted_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p class="flex justify-between"><span>"Subtotal"</span><span class="tabular-nums">"$120.00"</span></p>
            <Separator class="my-3 border-t border-dotted border-border bg-transparent" />
            <p class="flex justify-between font-medium"><span>"Total due"</span><span class="tabular-nums">"$132.00"</span></p>
        </div>
    }
}
// </dotted-separator>

// <separator-double-line>
fn separator_double_line() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-center text-sm">
            <p>"Awarded to"</p>
            <div class="my-4 flex flex-col gap-1" role="none">
                <Separator />
                <Separator />
            </div>
            <p>"For outstanding work"</p>
        </div>
    }
}
// </separator-double-line>

// <gradient-separator>
fn gradient_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Introduction"</p>
            <Separator class="my-4 bg-transparent bg-linear-to-r from-transparent via-border to-transparent" />
            <p>"Details"</p>
        </div>
    }
}
// </gradient-separator>

// <horizontal-separator>
fn horizontal_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <div>
                <h4 class="font-medium leading-none">"Kiln UI"</h4>
                <p class="mt-1 text-muted-foreground">"Components you copy and own."</p>
            </div>
            <Separator class="my-4" />
            <p>"Built with Leptos and Tailwind, with accessibility in from the start."</p>
        </div>
    }
}
// </horizontal-separator>

// <separator-in-navigation>
fn separator_in_navigation() -> impl IntoView {
    view! {
        <nav aria-label="Main" class="flex h-5 items-center gap-4 text-sm">
            <a href="#" class="hover:underline">"Home"</a>
            <Separator orientation=SeparatorOrientation::Vertical />
            <a href="#" class="hover:underline">"Products"</a>
            <Separator orientation=SeparatorOrientation::Vertical />
            <a href="#" class="hover:underline">"About"</a>
        </nav>
    }
}
// </separator-in-navigation>

// <inset-separator>
fn inset_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Section 1"</p>
            <Separator class="mx-8 my-4 w-auto" />
            <p>"Section 2"</p>
        </div>
    }
}
// </inset-separator>

// <separator-list>
fn separator_list() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            {[("Item 1", "Value 1"), ("Item 2", "Value 2"), ("Item 3", "Value 3")]
                .iter()
                .enumerate()
                .map(|(n, &(name, value))| view! {
                    {(n > 0).then(|| view! { <Separator class="my-2" /> })}
                    <p class="flex justify-between"><span>{name}</span><span class="text-muted-foreground">{value}</span></p>
                })
                .collect_view()}
        </div>
    }
}
// </separator-list>

// <separator-menu>
fn separator_menu() -> impl IntoView {
    view! {
        <div class="flex items-stretch gap-4 text-sm">
            {[("Settings", "Manage preferences"), ("Account", "Profile & security"), ("Help", "Support & docs")]
                .iter()
                .enumerate()
                .map(|(n, &(title, text))| view! {
                    {(n > 0).then(|| view! { <Separator orientation=SeparatorOrientation::Vertical class="h-auto" /> })}
                    <div>
                        <p class="font-medium">{title}</p>
                        <p class="text-muted-foreground">{text}</p>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </separator-menu>

// <separator-section-divider>
fn separator_section_divider() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <section>
                <h4 class="font-medium">"Profile"</h4>
                <p class="text-muted-foreground">"Your name, photo and bio."</p>
            </section>
            <Separator class="my-4" />
            <section>
                <h4 class="font-medium">"Preferences"</h4>
                <p class="text-muted-foreground">"Theme, language and time zone."</p>
            </section>
        </div>
    }
}
// </separator-section-divider>

// <separator-simple-line>
fn separator_simple_line() -> impl IntoView {
    view! {
        <Separator class="w-full max-w-sm" />
    }
}
// </separator-simple-line>

// <thick-separator>
fn thick_separator() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Chapter one"</p>
            <Separator class="my-4 h-1 rounded-full" />
            <p>"Chapter two"</p>
        </div>
    }
}
// </thick-separator>

// <separator-tight-spacing>
fn separator_tight_spacing() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Inbox"</p>
            <Separator class="my-1" />
            <p>"Drafts"</p>
        </div>
    }
}
// </separator-tight-spacing>

// <vertical-separator>
fn vertical_separator() -> impl IntoView {
    view! {
        <div class="flex h-5 items-center gap-4 text-sm">
            <span>"Blog"</span>
            <Separator orientation=SeparatorOrientation::Vertical />
            <span>"Docs"</span>
            <Separator orientation=SeparatorOrientation::Vertical />
            <span>"Source"</span>
        </div>
    }
}
// </vertical-separator>

// <separator-wide-spacing>
fn separator_wide_spacing() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Features"</p>
            <Separator class="my-8" />
            <p>"Testimonials"</p>
        </div>
    }
}
// </separator-wide-spacing>

// <separator-with-margins>
fn separator_with_margins() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col text-sm">
            <p>"Account"</p>
            <Separator class="my-6" />
            <p>"Billing"</p>
        </div>
    }
}
// </separator-with-margins>

// <separator-with-text-center>
fn separator_with_text_center() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3">
            <Separator class="flex-1" />
            <span class="text-xs uppercase tracking-wider text-muted-foreground">"or"</span>
            <Separator class="flex-1" />
        </div>
    }
}
// </separator-with-text-center>

// <separator-with-text-left>
fn separator_with_text_left() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3">
            <span class="text-sm text-muted-foreground">"Continue with"</span>
            <Separator class="flex-1" />
        </div>
    }
}
// </separator-with-text-left>

// <separator-with-text-right>
fn separator_with_text_right() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3">
            <Separator class="flex-1" />
            <a href="#" class="text-sm underline-offset-4 hover:underline">"More"</a>
        </div>
    }
}
// </separator-with-text-right>
