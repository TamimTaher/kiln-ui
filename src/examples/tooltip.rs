//! Examples of Tooltip: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CIRCLE_CHECK, INFO};
use crate::ui::button::{Size, Variant};
use crate::ui::kbd::Kbd;
use crate::ui::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "tooltip",
    title: "Tooltip",
    summary: "Hints that show on hover and focus: one line, a title with detail, an icon, a picture, a key hint, and all four sides.",
    examples: &[
        ("simple-tooltip", "Simple Tooltip", "Standard", "An outline button whose tooltip is one plain line."),
        ("tooltip-on-icon", "Tooltip on Icon", "Standard", "A round icon button with no visible words. The tooltip says what it is, and `aria-label` says it to a screen reader."),
        ("tooltip-positions", "Tooltip Positions", "Standard", "Four buttons, each opening its tooltip on the side it names."),
        ("tooltip-with-icon", "Tooltip with Icon", "Content", "A Status button whose tooltip puts a check icon before its line."),
        ("tooltip-with-image", "Tooltip with Image", "Content", "A Preview button whose tooltip holds a photo, a title and a line of detail."),
        ("tooltip-with-keyboard-shortcut", "Tooltip with Keyboard Shortcut", "Content", "A Save button whose tooltip names the action and shows its shortcut."),
        ("tooltip-with-longer-text", "Tooltip with Longer Text", "Standard", "A tooltip of two sentences, held to a narrow width so it wraps onto several lines."),
        ("tooltip-with-title-and-description", "Tooltip with Title and Description", "Content", "A tooltip with a bold title over a line of detail."),
    ],
    source: include_str!("tooltip.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "simple-tooltip" => simple_tooltip().into_any(),
        "tooltip-on-icon" => tooltip_on_icon().into_any(),
        "tooltip-positions" => tooltip_positions().into_any(),
        "tooltip-with-icon" => tooltip_with_icon().into_any(),
        "tooltip-with-image" => tooltip_with_image().into_any(),
        "tooltip-with-keyboard-shortcut" => tooltip_with_keyboard_shortcut().into_any(),
        "tooltip-with-longer-text" => tooltip_with_longer_text().into_any(),
        "tooltip-with-title-and-description" => tooltip_with_title_and_description().into_any(),
        _ => ().into_any(),
    }
}

// <simple-tooltip>
fn simple_tooltip() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Hover me"</TooltipTrigger>
            <TooltipContent>"This is a tooltip"</TooltipContent>
        </Tooltip>
    }
}
// </simple-tooltip>

// <tooltip-on-icon>
fn tooltip_on_icon() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline size=Size::Icon class="rounded-full" attr:aria-label="More information">
                <Icon d=INFO />
            </TooltipTrigger>
            <TooltipContent>"More information"</TooltipContent>
        </Tooltip>
    }
}
// </tooltip-on-icon>

// <tooltip-positions>
fn tooltip_positions() -> impl IntoView {
    let sides = [(Side::Top, "top"), (Side::Bottom, "bottom"), (Side::Left, "left"), (Side::Right, "right")];
    view! {
        <div class="flex flex-wrap justify-center gap-2">
            {sides
                .map(|(side, name)| view! {
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Outline class="capitalize">{name}</TooltipTrigger>
                        <TooltipContent side=side>{format!("Tooltip on {name}")}</TooltipContent>
                    </Tooltip>
                })
                .collect_view()}
        </div>
    }
}
// </tooltip-positions>

// <tooltip-with-icon>
fn tooltip_with_icon() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Status"</TooltipTrigger>
            <TooltipContent class="flex items-center gap-1.5 [&_svg]:size-3.5">
                <Icon d=CIRCLE_CHECK />
                "All systems operational"
            </TooltipContent>
        </Tooltip>
    }
}
// </tooltip-with-icon>

// <tooltip-with-image>
fn tooltip_with_image() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Preview"</TooltipTrigger>
            <TooltipContent class="w-44 p-2">
                <img
                    alt="Black headphones on a yellow background"
                    class="aspect-video w-full rounded-sm object-cover"
                    height="180"
                    width="320"
                    src="https://images.unsplash.com/photo-1505740420928-5e560c06d30e?w=320&q=80"
                />
                <p class="mt-2 font-semibold">"Product Preview"</p>
                <p class="opacity-80">"Wireless headphones, 30 hours of battery."</p>
            </TooltipContent>
        </Tooltip>
    }
}
// </tooltip-with-image>

// <tooltip-with-keyboard-shortcut>
fn tooltip_with_keyboard_shortcut() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Save"</TooltipTrigger>
            <TooltipContent class="flex items-center gap-2">
                "Save changes"
                <Kbd class="bg-background/20 text-background">"⌘S"</Kbd>
            </TooltipContent>
        </Tooltip>
    }
}
// </tooltip-with-keyboard-shortcut>

// <tooltip-with-longer-text>
fn tooltip_with_longer_text() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Hover for more info"</TooltipTrigger>
            <TooltipContent class="max-w-56 text-pretty">
                "This tooltip has more to say than most. It wraps onto several lines so it stays narrow and easy to read."
            </TooltipContent>
        </Tooltip>
    }
}
// </tooltip-with-longer-text>

// <tooltip-with-title-and-description>
fn tooltip_with_title_and_description() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Hover me"</TooltipTrigger>
            <TooltipContent class="max-w-56">
                <p class="font-semibold">"Pro Feature"</p>
                <p class="opacity-80">"Upgrade to Pro to unlock this feature."</p>
            </TooltipContent>
        </Tooltip>
    }
}
// </tooltip-with-title-and-description>
