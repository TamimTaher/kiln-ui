//! Examples of Hover Card: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CALENDAR, CIRCLE_HELP, CLOCK, CODE, FILE_TEXT, IMAGE, INFO, MAP_PIN, SHIELD_CHECK, STAR, TRENDING_UP, TRIANGLE_ALERT, USERS};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "hover-card",
    title: "Hover Card",
    summary: "Cards that open when you rest on something: profiles, previews of links, files, events and products, a figure's breakdown, and a word of explanation.",
    examples: &[
        ("hover-card-document-preview", "Document Preview", "Preview", "A file name that opens the file's size, kind, a line of summary and when it last changed."),
        ("hover-card-event-preview", "Event Preview", "Preview", "An event's name that opens when it is, how long it runs and how many are coming."),
        ("hover-card-financial-stats", "Financial Stats", "Stats", "A revenue tile that opens income, expenses, profit and the change on last month."),
        ("hover-card-growth-stats", "Growth Stats", "Stats", "A chip with an amount and its rise that opens this period beside the last."),
        ("hover-card-image-preview", "Image Preview", "Preview", "A file chip that opens a thumbnail of the picture with its size and format."),
        ("hover-card-info-with-icon-and-badge", "Info with Icon and Badge", "Info", "A Verified badge that opens what being verified means."),
        ("hover-card-info-with-title", "Info with Title", "Info", "An info icon beside a setting that opens a titled card with the limits of each plan."),
        ("hover-card-link-preview", "Link Preview", "Preview", "A link inside a sentence that opens the title, a summary and the site it leads to."),
        ("hover-card-performance-stats", "Performance Stats", "Stats", "An uptime badge that opens a health summary: a bar for uptime, response time and error rate."),
        ("hover-card-product-preview", "Product Preview", "Preview", "A product's name that opens its price, the old price struck through, a line about it, its rating and stock."),
        ("hover-card-profile-with-badge", "Profile with Badge", "Profile", "A name with a small avatar that opens a profile: a Pro badge, what they do, and when they joined."),
        ("hover-card-profile-with-follow-button", "Profile with Follow Button", "Profile", "A handle that opens a profile with follower counts and a Follow button across the card."),
        ("hover-card-profile-with-location", "Profile with Location", "Profile", "A handle that opens a wider profile: a bio, where they are, and when they joined."),
        ("hover-card-profile-with-stats", "Profile with Stats", "Profile", "A handle that opens a profile with three figures: posts, followers and following."),
        ("hover-card-simple-info-tooltip", "Simple Info Tooltip", "Info", "A help icon beside a setting that opens one sentence about it."),
        ("simple-profile-hover-card", "Simple Profile Hover Card", "Profile", "A handle that opens the least a profile can be: a photo, a name and one line."),
        ("hover-card-simple-stats", "Simple Stats", "Stats", "A views tile that opens the count for today, this week and this month."),
        ("hover-card-technical-info", "Technical Info", "Info", "A code icon beside an endpoint that opens its method, its path and what it needs."),
        ("hover-card-user-stats", "User Stats", "Stats", "An active-users tile that opens who is active, who is new, who is online now and the peak."),
        ("hover-card-warning-info", "Warning Info", "Info", "A banner about an offer with a Details button that opens its terms."),
    ],
    source: include_str!("hover_card.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "hover-card-document-preview" => hover_card_document_preview().into_any(),
        "hover-card-event-preview" => hover_card_event_preview().into_any(),
        "hover-card-financial-stats" => hover_card_financial_stats().into_any(),
        "hover-card-growth-stats" => hover_card_growth_stats().into_any(),
        "hover-card-image-preview" => hover_card_image_preview().into_any(),
        "hover-card-info-with-icon-and-badge" => hover_card_info_with_icon_and_badge().into_any(),
        "hover-card-info-with-title" => hover_card_info_with_title().into_any(),
        "hover-card-link-preview" => hover_card_link_preview().into_any(),
        "hover-card-performance-stats" => hover_card_performance_stats().into_any(),
        "hover-card-product-preview" => hover_card_product_preview().into_any(),
        "hover-card-profile-with-badge" => hover_card_profile_with_badge().into_any(),
        "hover-card-profile-with-follow-button" => hover_card_profile_with_follow_button().into_any(),
        "hover-card-profile-with-location" => hover_card_profile_with_location().into_any(),
        "hover-card-profile-with-stats" => hover_card_profile_with_stats().into_any(),
        "hover-card-simple-info-tooltip" => hover_card_simple_info_tooltip().into_any(),
        "simple-profile-hover-card" => simple_profile_hover_card().into_any(),
        "hover-card-simple-stats" => hover_card_simple_stats().into_any(),
        "hover-card-technical-info" => hover_card_technical_info().into_any(),
        "hover-card-user-stats" => hover_card_user_stats().into_any(),
        "hover-card-warning-info" => hover_card_warning_info().into_any(),
        _ => ().into_any(),
    }
}

// <hover-card-document-preview>
fn hover_card_document_preview() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"Project Proposal.pdf"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=FILE_TEXT /></span>
                    <div class="flex flex-col">
                        <span class="font-semibold">"Project Proposal.pdf"</span>
                        <span class="text-xs text-muted-foreground">"2.4 MB · PDF Document"</span>
                    </div>
                </div>
                <p class="text-muted-foreground">"The plan for the second quarter: goals, a timeline and the budget."</p>
                <p class="text-xs text-muted-foreground">"Last modified March 12, 2026"</p>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-document-preview>

// <hover-card-event-preview>
fn hover_card_event_preview() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"Team Planning Session"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <div class="flex items-center justify-between gap-2">
                    <span class="font-semibold">"Team Planning Session"</span>
                    <Badge variant=BadgeVariant::Secondary>"Upcoming"</Badge>
                </div>
                <p class="text-muted-foreground">"Priorities for the next quarter, and who takes what."</p>
                <ul class="flex flex-col gap-1 text-muted-foreground [&_svg]:size-3.5">
                    <li class="flex items-center gap-2"><Icon d=CALENDAR />"Thursday, March 19"</li>
                    <li class="flex items-center gap-2"><Icon d=CLOCK />"10:00 AM, 90 minutes"</li>
                    <li class="flex items-center gap-2"><Icon d=USERS />"12 attendees"</li>
                </ul>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-event-preview>

// <hover-card-financial-stats>
fn hover_card_financial_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default flex-col gap-0.5 rounded-lg border border-border px-4 py-3 text-start"><span class="text-xs text-muted-foreground">"Monthly Revenue"</span><span class="text-2xl font-semibold tabular-nums">"$45.2k"</span></HoverCardTrigger>
            <HoverCardContent class="flex w-64 max-w-full flex-col gap-2">
                <span class="font-semibold">"March"</span>
                <dl class="grid grid-cols-2 gap-y-1">
                    <dt class="text-muted-foreground">"Income"</dt><dd class="text-end tabular-nums">"$45,200"</dd>
                    <dt class="text-muted-foreground">"Expenses"</dt><dd class="text-end tabular-nums">"$28,400"</dd>
                    <dt class="text-muted-foreground">"Net profit"</dt><dd class="text-end tabular-nums">"$16,800"</dd>
                    <dt class="text-muted-foreground">"vs last month"</dt><dd class="text-end tabular-nums">"+8.2%"</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-financial-stats>

// <hover-card-growth-stats>
fn hover_card_growth_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default items-center gap-2 rounded-full border border-border px-3 py-1 text-sm"><span class="font-medium tabular-nums">"$12,543"</span><span class="flex items-center gap-1 text-emerald-600 [&_svg]:size-3.5"><Icon d=TRENDING_UP />"12.5%"</span></HoverCardTrigger>
            <HoverCardContent class="flex w-56 max-w-full flex-col gap-2">
                <span class="font-semibold">"Growth"</span>
                <dl class="grid grid-cols-2 gap-y-1">
                    <dt class="text-muted-foreground">"Current"</dt><dd class="text-end tabular-nums">"$12,543"</dd>
                    <dt class="text-muted-foreground">"Previous"</dt><dd class="text-end tabular-nums">"$11,150"</dd>
                    <dt class="text-muted-foreground">"Change"</dt><dd class="text-end tabular-nums">"+$1,393"</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-growth-stats>

// <hover-card-image-preview>
fn hover_card_image_preview() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default items-center gap-2 rounded-md border border-border px-2 py-1 text-sm [&_svg]:size-4"><Icon d=IMAGE />"hero-banner.jpg"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <img alt="A mountain lake under a pale sky" class="aspect-video w-full rounded-md object-cover" height="180" width="320" src="https://images.unsplash.com/photo-1465869185982-5a1a7522cbcb?auto=format&fit=crop&w=320&q=80" />
                <p class="text-xs text-muted-foreground">"1920 × 1080 · 1.2 MB · JPEG"</p>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-image-preview>

// <hover-card-info-with-icon-and-badge>
fn hover_card_info_with_icon_and_badge() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="cursor-default"><Badge variant=BadgeVariant::Secondary><span data-icon="inline-start" class="flex"><Icon d=SHIELD_CHECK /></span>"Verified"</Badge></HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <span class="flex items-center gap-2 font-semibold [&_svg]:size-4"><Icon d=SHIELD_CHECK />"Verified Account"</span>
                <p class="text-muted-foreground">"We have confirmed who runs this account. Verified accounts follow extra security checks."</p>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-info-with-icon-and-badge>

// <hover-card-info-with-title>
fn hover_card_info_with_title() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1 text-sm font-medium">
            "API Rate Limit"
            <HoverCard>
                <HoverCardTrigger variant=Variant::Ghost class="size-6 rounded-full p-0 text-muted-foreground [&_svg]:size-3.5" attr:aria-label="About the rate limit">
                    <Icon d=INFO />
                </HoverCardTrigger>
                <HoverCardContent class="flex w-64 max-w-full flex-col gap-2">
                    <span class="font-semibold">"Rate Limiting"</span>
                    <dl class="grid grid-cols-2 gap-y-1">
                        <dt class="text-muted-foreground">"Free"</dt><dd class="text-end tabular-nums">"100 / hour"</dd>
                        <dt class="text-muted-foreground">"Pro"</dt><dd class="text-end tabular-nums">"1,000 / hour"</dd>
                        <dt class="text-muted-foreground">"Enterprise"</dt><dd class="text-end tabular-nums">"Unlimited"</dd>
                    </dl>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
// </hover-card-info-with-title>

// <hover-card-link-preview>
fn hover_card_link_preview() -> impl IntoView {
    view! {
        <p class="max-w-sm text-sm">
            "You can read more about it in "
            <HoverCard>
                <HoverCardTrigger href="#" class="font-medium underline underline-offset-4">"this article"</HoverCardTrigger>
                <HoverCardContent class="flex w-72 max-w-full flex-col gap-1">
                    <span class="font-semibold">"Designing for the keyboard first"</span>
                    <span class="text-muted-foreground">"Why every menu, dialog and form should work without a mouse, and how to get there."</span>
                    <span class="text-xs text-muted-foreground">"example.com"</span>
                </HoverCardContent>
            </HoverCard>
            " before you start."
        </p>
    }
}
// </hover-card-link-preview>

// <hover-card-performance-stats>
fn hover_card_performance_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="cursor-default"><Badge variant=BadgeVariant::Outline>"98.5% Uptime"</Badge></HoverCardTrigger>
            <HoverCardContent class="flex w-64 max-w-full flex-col gap-2">
                <div class="flex items-center justify-between gap-2">
                    <span class="font-semibold">"System Performance"</span>
                    <span class="text-xs font-medium text-emerald-600">"Healthy"</span>
                </div>
                <Progress aria_label="Uptime" value=98.5 />
                <dl class="grid grid-cols-2 gap-y-1">
                    <dt class="text-muted-foreground">"Response time"</dt><dd class="text-end tabular-nums">"124ms"</dd>
                    <dt class="text-muted-foreground">"Error rate"</dt><dd class="text-end tabular-nums">"0.02%"</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-performance-stats>

// <hover-card-product-preview>
fn hover_card_product_preview() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"Wireless Headphones Pro"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <span class="font-semibold">"Wireless Headphones Pro"</span>
                <p class="flex items-baseline gap-2"><span class="text-lg font-semibold tabular-nums">"$299"</span><s class="text-muted-foreground tabular-nums">"$349"</s></p>
                <p class="text-muted-foreground">"Noise cancelling, with 30 hours of battery."</p>
                <p class="flex items-center justify-between text-xs">
                    <span class="flex items-center gap-1 [&_svg]:size-3.5 [&_svg]:fill-amber-500 [&_svg]:text-amber-500"><Icon d=STAR />"4.8"</span>
                    <span class="font-medium text-emerald-600">"In Stock"</span>
                </p>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-product-preview>

// <hover-card-profile-with-badge>
fn hover_card_profile_with_badge() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default items-center gap-2 text-sm font-medium"><img alt="" class="size-5 rounded-full" src="https://avatar.vercel.sh/haydenbleasel" />"Hayden Bleasel"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/haydenbleasel" />
                        <AvatarFallback>"HB"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <span class="flex items-center gap-2 font-semibold">"Hayden Bleasel"<Badge variant=BadgeVariant::Secondary>"Pro"</Badge></span>
                        <span class="text-muted-foreground">"Product Designer"</span>
                    </div>
                </div>
                <p class="text-xs text-muted-foreground">"Joined March 2020"</p>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-profile-with-badge>

// <hover-card-profile-with-follow-button>
fn hover_card_profile_with_follow_button() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"@haydenbleasel"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/haydenbleasel" />
                        <AvatarFallback>"HB"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <span class="font-semibold">"Hayden Bleasel"</span>
                        <span class="text-muted-foreground">"@haydenbleasel"</span>
                    </div>
                </div>
                <p class="flex gap-4"><span><span class="font-semibold tabular-nums">"2.5k"</span>" followers"</span><span><span class="font-semibold tabular-nums">"180"</span>" following"</span></p>
                <Button size=Size::Sm class="w-full">"Follow"</Button>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-profile-with-follow-button>

// <hover-card-profile-with-location>
fn hover_card_profile_with_location() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"@haydenbleasel"</HoverCardTrigger>
            <HoverCardContent class="flex w-80 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/haydenbleasel" />
                        <AvatarFallback>"HB"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <span class="font-semibold">"Hayden Bleasel"</span>
                        <span class="text-muted-foreground">"@haydenbleasel"</span>
                    </div>
                </div>
                <p>"Designing and building tools for people who make software."</p>
                <ul class="flex flex-col gap-1 text-xs text-muted-foreground [&_svg]:size-3.5">
                    <li class="flex items-center gap-2"><Icon d=MAP_PIN />"San Francisco"</li>
                    <li class="flex items-center gap-2"><Icon d=CALENDAR />"Joined 2020"</li>
                </ul>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-profile-with-location>

// <hover-card-profile-with-stats>
fn hover_card_profile_with_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"@haydenbleasel"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/haydenbleasel" />
                        <AvatarFallback>"HB"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <span class="font-semibold">"Hayden Bleasel"</span>
                        <span class="text-muted-foreground">"@haydenbleasel"</span>
                    </div>
                </div>
                <p class="text-muted-foreground">"Product Designer"</p>
                <dl class="grid grid-cols-3 text-center">
                    <div><dd class="font-semibold tabular-nums">"243"</dd><dt class="text-xs text-muted-foreground">"Posts"</dt></div>
                    <div><dd class="font-semibold tabular-nums">"2.5k"</dd><dt class="text-xs text-muted-foreground">"Followers"</dt></div>
                    <div><dd class="font-semibold tabular-nums">"180"</dd><dt class="text-xs text-muted-foreground">"Following"</dt></div>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-profile-with-stats>

// <hover-card-simple-info-tooltip>
fn hover_card_simple_info_tooltip() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1 text-sm font-medium">
            "Storage Limit"
            <HoverCard>
                <HoverCardTrigger variant=Variant::Ghost class="size-6 rounded-full p-0 text-muted-foreground [&_svg]:size-3.5" attr:aria-label="About the storage limit">
                    <Icon d=CIRCLE_HELP />
                </HoverCardTrigger>
                <HoverCardContent class="w-64 max-w-full">
                    "Your plan includes 100GB of storage. Upgrade to add more."
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
// </hover-card-simple-info-tooltip>

// <simple-profile-hover-card>
fn simple_profile_hover_card() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link>"@haydenbleasel"</HoverCardTrigger>
            <HoverCardContent class="flex w-64 max-w-full flex-col gap-2">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/haydenbleasel" />
                        <AvatarFallback>"HB"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <span class="font-semibold">"Hayden Bleasel"</span>
                        <span class="text-muted-foreground">"Product Designer"</span>
                    </div>
                </div>
            </HoverCardContent>
        </HoverCard>
    }
}
// </simple-profile-hover-card>

// <hover-card-simple-stats>
fn hover_card_simple_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default flex-col gap-0.5 rounded-lg border border-border px-4 py-3 text-start"><span class="text-xs text-muted-foreground">"Total Views"</span><span class="text-2xl font-semibold tabular-nums">"12,543"</span></HoverCardTrigger>
            <HoverCardContent class="flex w-56 max-w-full flex-col gap-2">
                <span class="font-semibold">"Views"</span>
                <dl class="grid grid-cols-2 gap-y-1">
                    <dt class="text-muted-foreground">"Today"</dt><dd class="text-end tabular-nums">"432"</dd>
                    <dt class="text-muted-foreground">"This week"</dt><dd class="text-end tabular-nums">"2,891"</dd>
                    <dt class="text-muted-foreground">"This month"</dt><dd class="text-end tabular-nums">"12,543"</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-simple-stats>

// <hover-card-technical-info>
fn hover_card_technical_info() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1 text-sm font-medium">
            "API Endpoint"
            <HoverCard>
                <HoverCardTrigger variant=Variant::Ghost class="size-6 rounded-full p-0 text-muted-foreground [&_svg]:size-3.5" attr:aria-label="About the endpoint">
                    <Icon d=CODE />
                </HoverCardTrigger>
                <HoverCardContent class="flex w-64 max-w-full flex-col gap-2">
                    <p class="flex items-center gap-2 font-mono text-xs">
                        <Badge variant=BadgeVariant::Secondary>"GET"</Badge>
                        "/api/v1/users"
                    </p>
                    <p class="text-xs text-muted-foreground">"Bearer Token Required"</p>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
// </hover-card-technical-info>

// <hover-card-user-stats>
fn hover_card_user_stats() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger class="flex w-fit cursor-default flex-col gap-0.5 rounded-lg border border-border px-4 py-3 text-start"><span class="text-xs text-muted-foreground">"Active Users"</span><span class="text-2xl font-semibold tabular-nums">"8,432"</span></HoverCardTrigger>
            <HoverCardContent class="flex w-56 max-w-full flex-col gap-2">
                <span class="font-semibold">"Users"</span>
                <dl class="grid grid-cols-2 gap-y-1">
                    <dt class="text-muted-foreground">"Active"</dt><dd class="text-end tabular-nums">"8,432"</dd>
                    <dt class="text-muted-foreground">"New"</dt><dd class="text-end tabular-nums">"612"</dd>
                    <dt class="text-muted-foreground">"Online now"</dt><dd class="text-end tabular-nums">"1,234"</dd>
                    <dt class="text-muted-foreground">"Peak"</dt><dd class="text-end tabular-nums">"3,421"</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hover-card-user-stats>

// <hover-card-warning-info>
fn hover_card_warning_info() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center justify-between gap-3 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2 text-sm">
            <span class="flex items-center gap-2 font-medium [&_svg]:size-4"><Icon d=TRIANGLE_ALERT />"Limited time offer"</span>
            <HoverCard>
                <HoverCardTrigger variant=Variant::Outline class="h-7 px-2 text-xs">"Details"</HoverCardTrigger>
                <HoverCardContent class="flex w-64 max-w-full flex-col gap-1">
                    <span class="font-semibold">"50% off your first month"</span>
                    <span class="text-muted-foreground">"For new subscriptions. The offer ends December 31st."</span>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
// </hover-card-warning-info>
