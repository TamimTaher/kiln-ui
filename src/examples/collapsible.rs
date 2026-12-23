//! Examples of Collapsible: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHEVRONS_UP_DOWN, CHEVRON_DOWN, CIRCLE_HELP, CODE, INBOX, INFO, PLUS, SETTINGS, TRIANGLE_ALERT};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Size, Variant};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "collapsible",
    title: "Collapsible",
    summary: "One thing that opens and closes: a plain toggle, cards, FAQ rows, outlined boxes for notes and warnings, and groups in a sidebar.",
    examples: &[
        ("card-collapsible", "Card Collapsible", "Card", "A card whose heading opens a list of three features. The chevron turns when it is open."),
        ("collapsible-card-with-badge", "Card with Badge", "Card", "A card heading with a New badge beside it, opening to a line of description."),
        ("collapsible-card-with-icon-header", "Card with Icon Header", "Card", "A card heading with an icon in a tile, a title and a hint to press it, opening to a paragraph."),
        ("collapsible-with-icon", "Collapsible with Icon", "Standard", "A link-like trigger with a plus that turns into a cross, revealing two short paragraphs."),
        ("controlled-collapsible", "Controlled Collapsible", "Standard", "The open state is kept in a signal, so a line outside the collapsible can say whether it is open."),
        ("collapsible-dashed-outline", "Dashed Outline", "Outline", "A dashed box for optional settings that opens to two options and their states."),
        ("collapsible-faq-card-style", "FAQ Card Style", "Faq", "A question as a card that tints on hover and opens to its answer."),
        ("collapsible-faq-item", "FAQ Item", "Faq", "A question over a bottom border, with a plus that turns into a cross."),
        ("collapsible-faq-with-badge", "FAQ with Badge", "Faq", "A question with a Popular badge beside it."),
        ("collapsible-faq-with-icon", "FAQ with Icon", "Faq", "A bordered question led by a help icon. The answer is indented to line up with the question."),
        ("collapsible-info-box-outline", "Info Box Outline", "Outline", "A box tinted with the info color that opens to a short notice."),
        ("inline-trigger-collapsible", "Inline Trigger Collapsible", "Standard", "A question with a small up-down button at its end, opening to a one-line answer."),
        ("collapsible-minimal-sidebar-group", "Minimal Sidebar Group", "Sidebar", "A sidebar group label that opens to its three pages."),
        ("collapsible-nested-card-content", "Nested Card Content", "Card", "A product card that opens to its measurements, one to a row."),
        ("collapsible-nested-sidebar-items", "Nested Sidebar Items", "Sidebar", "Two levels in a sidebar: a section opens to a group, which opens to its pages."),
        ("collapsible-numbered-faq", "Numbered FAQ", "Faq", "A numbered question. The answer is indented to sit under the question, past the number."),
        ("outlined-collapsible", "Outlined Collapsible", "Outline", "A box with a heavy outline that opens to a few facts about the system."),
        ("collapsible-settings-menu", "Settings Menu", "Sidebar", "A menu row with a settings icon that opens to three pages under it."),
        ("collapsible-sidebar-with-counts", "Sidebar with Counts", "Sidebar", "An Inbox row with its count that opens to two folders, each with a count of its own."),
        ("simple-collapsible", "Simple Collapsible", "Standard", "A ghost button with a chevron that shows and hides one paragraph."),
        ("subtle-card-collapsible", "Subtle Card Collapsible", "Card", "A dashed, muted card whose trigger reveals a few lines of source code."),
        ("text-only-collapsible", "Text-only Collapsible", "Standard", "A heading with a bracketed word for its control, and no icon anywhere."),
        ("collapsible-warning-outline", "Warning Outline", "Outline", "A box tinted with the warning color, with an alert icon and a hint to press it for the details."),
    ],
    source: include_str!("collapsible.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "card-collapsible" => card_collapsible().into_any(),
        "collapsible-card-with-badge" => collapsible_card_with_badge().into_any(),
        "collapsible-card-with-icon-header" => collapsible_card_with_icon_header().into_any(),
        "collapsible-with-icon" => collapsible_with_icon().into_any(),
        "controlled-collapsible" => controlled_collapsible().into_any(),
        "collapsible-dashed-outline" => collapsible_dashed_outline().into_any(),
        "collapsible-faq-card-style" => collapsible_faq_card_style().into_any(),
        "collapsible-faq-item" => collapsible_faq_item().into_any(),
        "collapsible-faq-with-badge" => collapsible_faq_with_badge().into_any(),
        "collapsible-faq-with-icon" => collapsible_faq_with_icon().into_any(),
        "collapsible-info-box-outline" => collapsible_info_box_outline().into_any(),
        "inline-trigger-collapsible" => inline_trigger_collapsible().into_any(),
        "collapsible-minimal-sidebar-group" => collapsible_minimal_sidebar_group().into_any(),
        "collapsible-nested-card-content" => collapsible_nested_card_content().into_any(),
        "collapsible-nested-sidebar-items" => collapsible_nested_sidebar_items().into_any(),
        "collapsible-numbered-faq" => collapsible_numbered_faq().into_any(),
        "outlined-collapsible" => outlined_collapsible().into_any(),
        "collapsible-settings-menu" => collapsible_settings_menu().into_any(),
        "collapsible-sidebar-with-counts" => collapsible_sidebar_with_counts().into_any(),
        "simple-collapsible" => simple_collapsible().into_any(),
        "subtle-card-collapsible" => subtle_card_collapsible().into_any(),
        "text-only-collapsible" => text_only_collapsible().into_any(),
        "collapsible-warning-outline" => collapsible_warning_outline().into_any(),
        _ => ().into_any(),
    }
}

// <card-collapsible>
fn card_collapsible() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                "Features"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <ul class="mt-3 flex list-disc flex-col gap-1 ps-5 text-sm text-muted-foreground">
                    <li>"Unlimited projects"</li>
                    <li>"Priority support"</li>
                    <li>"Custom domains"</li>
                </ul>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </card-collapsible>

// <collapsible-card-with-badge>
fn collapsible_card_with_badge() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-2">"Premium Features"<Badge>"New"</Badge></span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-3 text-sm text-muted-foreground">"Advanced analytics, team roles and an audit log, included in the Premium plan."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-card-with-badge>

// <collapsible-card-with-icon-header>
fn collapsible_card_with_icon_header() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-3">
                    <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=INFO /></span>
                    <span class="flex flex-col">
                        "Additional Information"
                        <span class="text-xs font-normal text-muted-foreground">"Click to expand"</span>
                    </span>
                </span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-3 text-sm text-muted-foreground">"Orders ship within two working days. You'll get a tracking link by email as soon as yours leaves."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-card-with-icon-header>

// <collapsible-with-icon>
fn collapsible_with_icon() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm">
            <CollapsibleTrigger class="group flex cursor-pointer items-center gap-2 text-sm font-medium outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex transition-transform group-aria-expanded:rotate-45 [&_svg]:size-4"><Icon d=PLUS /></span>
                "Show more information"
            </CollapsibleTrigger>
            <CollapsibleContent class="mt-2 flex flex-col gap-2 text-sm text-muted-foreground">
                <p>"This is the first paragraph of the extra detail."</p>
                <p>"And this is the second, for readers who want all of it."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-with-icon>

// <controlled-collapsible>
fn controlled_collapsible() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Collapsible open=open class="flex w-full max-w-sm flex-col gap-2">
            <div class="flex items-center justify-between gap-3">
                <span class="text-sm">"Status: "<span class="font-medium">{move || if open.get() { "Open" } else { "Closed" }}</span></span>
                <CollapsibleTrigger variant=Variant::Outline size=Size::Sm>"Toggle content"</CollapsibleTrigger>
            </div>
            <CollapsibleContent>
                <p class="rounded-md border border-border px-4 py-2 text-sm">"This content is shown while the signal is true."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </controlled-collapsible>

// <collapsible-dashed-outline>
fn collapsible_dashed_outline() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-dashed border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                "Optional Configuration"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <dl class="mt-3 grid grid-cols-2 gap-y-1 text-sm">
                    <dt class="text-muted-foreground">"Option A"</dt><dd class="text-end">"Enabled"</dd>
                    <dt class="text-muted-foreground">"Option B"</dt><dd class="text-end">"Disabled"</dd>
                </dl>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-dashed-outline>

// <collapsible-faq-card-style>
fn collapsible_faq_card_style() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border transition-colors hover:bg-muted/50">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring p-4">
                "Do you offer a free trial?"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="px-4 pb-4 text-sm text-muted-foreground">"Yes. Every plan starts with 14 days free, and no card is needed."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-faq-card-style>

// <collapsible-faq-item>
fn collapsible_faq_item() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm border-b border-border pb-3">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                "How do I get started?"
                <span class="flex transition-transform group-aria-expanded:rotate-45 [&_svg]:size-4"><Icon d=PLUS /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-2 text-sm text-muted-foreground">"Create an account, make a project, and invite your team."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-faq-item>

// <collapsible-faq-with-badge>
fn collapsible_faq_with_badge() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex flex-wrap items-center gap-2">"What's in the Enterprise plan?"<Badge variant=BadgeVariant::Secondary>"Popular"</Badge></span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-3 text-sm text-muted-foreground">"Single sign-on, an audit log, a named contact and an uptime agreement."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-faq-with-badge>

// <collapsible-faq-with-icon>
fn collapsible_faq_with_icon() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=CIRCLE_HELP />"Which payment methods do you accept?"</span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-2 ps-6 text-sm text-muted-foreground">"All major cards, and bank transfer on annual plans."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-faq-with-icon>

// <collapsible-info-box-outline>
fn collapsible_info_box_outline() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-info/40 bg-info/10 p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:text-info-foreground"><Icon d=INFO />"Important Notice"</span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-2 ps-6 text-sm">"We're doing maintenance on Sunday from 2 to 4 AM. The app will be read-only."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-info-box-outline>

// <inline-trigger-collapsible>
fn inline_trigger_collapsible() -> impl IntoView {
    view! {
        <Collapsible class="flex w-full max-w-sm flex-col gap-2">
            <div class="flex items-center justify-between gap-2">
                <h4 class="text-sm font-semibold">"Can I use this in my project?"</h4>
                <CollapsibleTrigger variant=Variant::Ghost size=Size::IconXs>
                    <Icon d=CHEVRONS_UP_DOWN />
                    <span class="sr-only">"Toggle answer"</span>
                </CollapsibleTrigger>
            </div>
            <CollapsibleContent>
                <p class="text-sm text-muted-foreground">"Yes. It's free for personal and commercial work."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </inline-trigger-collapsible>

// <collapsible-minimal-sidebar-group>
fn collapsible_minimal_sidebar_group() -> impl IntoView {
    view! {
        <Collapsible default_open=true class="w-56">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 justify-between text-xs font-medium uppercase tracking-wider text-muted-foreground">
                "Getting Started"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent class="flex flex-col">
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Introduction"</a>
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Installation"</a>
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Quick Start"</a>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-minimal-sidebar-group>

// <collapsible-nested-card-content>
fn collapsible_nested_card_content() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                "Product Details"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <dl class="mt-3 flex flex-col divide-y divide-border text-sm">
                    <div class="flex justify-between py-2"><dt class="text-muted-foreground">"Dimensions"</dt><dd>"30 × 20 × 10 cm"</dd></div>
                    <div class="flex justify-between py-2"><dt class="text-muted-foreground">"Weight"</dt><dd>"1.2 kg"</dd></div>
                    <div class="flex justify-between py-2"><dt class="text-muted-foreground">"Material"</dt><dd>"Aluminium"</dd></div>
                </dl>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-nested-card-content>

// <collapsible-nested-sidebar-items>
fn collapsible_nested_sidebar_items() -> impl IntoView {
    view! {
        <Collapsible default_open=true class="w-56">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 justify-between font-medium">
                "Documentation"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent class="ms-3 border-s border-border ps-2">
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="group flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 justify-between">
                        "Components"
                        <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
                    </CollapsibleTrigger>
                    <CollapsibleContent class="ms-3 flex flex-col border-s border-border ps-2">
                        <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Button"</a>
                        <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Input"</a>
                    </CollapsibleContent>
                </Collapsible>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-nested-sidebar-items>

// <collapsible-numbered-faq>
fn collapsible_numbered_faq() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm border-b border-border pb-3">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-3">
                    <span class="flex size-6 shrink-0 items-center justify-center rounded-full bg-muted text-xs tabular-nums">"1"</span>
                    "How do I cancel my subscription?"
                </span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-2 ps-9 text-sm text-muted-foreground">"From Settings, then Billing. You keep access until the end of the period you paid for."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-numbered-faq>

// <outlined-collapsible>
fn outlined_collapsible() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border-2 border-border p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                "System Information"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <dl class="mt-3 grid grid-cols-2 gap-y-1 text-sm">
                    <dt class="text-muted-foreground">"Version"</dt><dd class="text-end tabular-nums">"2.1.0"</dd>
                    <dt class="text-muted-foreground">"Status"</dt><dd class="text-end">"Active"</dd>
                    <dt class="text-muted-foreground">"Last update"</dt><dd class="text-end">"2 days ago"</dd>
                </dl>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </outlined-collapsible>

// <collapsible-settings-menu>
fn collapsible_settings_menu() -> impl IntoView {
    view! {
        <Collapsible class="w-56">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 font-medium">
                <Icon d=SETTINGS />
                "Preferences"
                <span class="ms-auto"><span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span></span>
            </CollapsibleTrigger>
            <CollapsibleContent class="ms-4 flex flex-col border-s border-border ps-2">
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Profile"</a>
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Notifications"</a>
                <a href="#" class="block rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Privacy"</a>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-settings-menu>

// <collapsible-sidebar-with-counts>
fn collapsible_sidebar_with_counts() -> impl IntoView {
    view! {
        <Collapsible default_open=true class="w-56">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 font-medium">
                <Icon d=INBOX />
                "Inbox"
                <Badge variant=BadgeVariant::Secondary class="ms-auto tabular-nums">"12"</Badge>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent class="ms-4 flex flex-col border-s border-border ps-2">
                <a href="#" class="flex items-center justify-between rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Unread"<span class="tabular-nums">"8"</span></a>
                <a href="#" class="flex items-center justify-between rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Starred"<span class="tabular-nums">"4"</span></a>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-sidebar-with-counts>

// <simple-collapsible>
fn simple_collapsible() -> impl IntoView {
    view! {
        <Collapsible class="flex w-full max-w-sm flex-col items-start gap-2">
            <CollapsibleTrigger variant=Variant::Ghost class="group">
                "Toggle"
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="text-sm text-muted-foreground">"This is the collapsible content. It is hidden until you press the button."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </simple-collapsible>

// <subtle-card-collapsible>
fn subtle_card_collapsible() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-dashed border-border bg-muted/40 p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring text-muted-foreground">
                <span class="flex items-center gap-2 [&_svg]:size-4"><Icon d=CODE />"View source code"</span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <pre class="mt-3 overflow-x-auto rounded-md bg-background p-3 font-mono text-xs"><code>"fn hello() {\n    println!(\"Hello, world!\");\n}"</code></pre>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </subtle-card-collapsible>

// <text-only-collapsible>
fn text_only_collapsible() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Collapsible open=open class="w-full max-w-sm">
            <div class="flex items-baseline gap-2 text-sm">
                <h4 class="font-semibold">"Settings"</h4>
                <CollapsibleTrigger class="cursor-pointer text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring">
                    {move || if open.get() { "[collapse]" } else { "[expand]" }}
                </CollapsibleTrigger>
            </div>
            <CollapsibleContent>
                <ul class="mt-2 flex flex-col gap-1 text-sm text-muted-foreground">
                    <li>"Option 1"</li>
                    <li>"Option 2"</li>
                    <li>"Option 3"</li>
                </ul>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </text-only-collapsible>

// <collapsible-warning-outline>
fn collapsible_warning_outline() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border border-warning/40 bg-warning/10 p-4">
            <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between gap-3 text-start text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:text-warning-foreground">
                    <Icon d=TRIANGLE_ALERT />
                    <span class="flex flex-col">"Warning"<span class="text-xs font-normal text-muted-foreground">"Click to view details"</span></span>
                </span>
                <span class="flex transition-transform group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="mt-2 ps-6 text-sm">"Your storage is 90% full. New uploads will fail when it runs out."</p>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </collapsible-warning-outline>
