//! Examples of Navigation Menu: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ACCESSIBILITY, BELL, BOOK_OPEN, BOT, BRIEFCASE, BUILDING, CHART_COLUMN, CLOUD, CODE, COMPONENT, DATABASE, FILE_TEXT, GAUGE, GLOBE, HEART, LANDMARK, LAYERS, NEWSPAPER, PACKAGE, PALETTE, PIE_CHART, PLAY, SERVER, SHIELD, SHOPPING_BAG, SPARKLES, STAR, TERMINAL, USERS, VIDEO, ZAP};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::navigation_menu::{NAVIGATION_MENU_TRIGGER, NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger};
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "navigation-menu",
    title: "Navigation Menu",
    summary: "A site's top menu and what drops from it: plain lists, icon grids, sections with headings, badges, pricing, customer quotes, statistics, and wide mega menus.",
    examples: &[
        ("navigation-menu-case-studies-and-testimonials", "Case Studies & Testimonials", "Marketing", "A Success Stories menu of four customer quotes, each with a logo, five stars and who said it."),
        ("navigation-menu-dashboard-style-with-stats", "Dashboard-style with Stats", "Complex", "An Analytics menu that leads with four live figures, then two columns of reports."),
        ("navigation-menu-feature-cards-with-icons", "Feature Cards with Icons", "Features", "A Platform Features menu of six cards in two columns, each an icon, a title and a line about it."),
        ("navigation-menu-feature-categories", "Feature Categories", "Features", "A Solutions menu of six headings in two columns, with two described links under each."),
        ("navigation-menu-feature-grid-layout", "Feature Grid Layout", "Features", "A Developer Tools menu of nine icon links in three columns."),
        ("navigation-menu-feature-sections-with-headers", "Feature Sections with Headers", "Features", "A Collaboration menu in three labeled sections: Team Tools, Project Tools and Management."),
        ("navigation-menu-features-with-badges", "Features with Badges", "Features", "A What's New menu of six features, each with an icon, a line about it and a badge for how new it is."),
        ("navigation-menu-full-mega-menu", "Full Mega Menu", "Complex", "A wide Platform menu: three columns for features, resources and the company, and two buttons along the bottom."),
        ("navigation-menu-industry-solutions", "Industry Solutions", "Marketing", "An Industries menu with a heading over six tiles in three columns, one for each industry."),
        ("navigation-menu-mixed-content-types", "Mixed Content Types", "Complex", "A Solutions mega menu that mixes four solution cards, a webinar promotion and a panel that invites you to start."),
        ("navigation-menu-mixed-links-and-dropdowns", "Mixed Links and Dropdowns", "Standard", "A site menu where two items open lists and two are plain links."),
        ("navigation-menu-multi-level-nested-navigation", "Multi-level Nested Navigation", "Complex", "A Products menu of two areas, each with subcategories and, indented under those, the links themselves."),
        ("navigation-menu-navigation-with-descriptions", "Navigation with Descriptions", "Standard", "A Resources menu of three links, each with an icon and a line saying what is behind it."),
        ("navigation-menu-navigation-with-icons", "Navigation with Icons", "Standard", "A Features menu of four one-line links, each starting with an icon."),
        ("navigation-menu-navigation-without-viewport", "Navigation without Viewport", "Standard", "Two menus that each open a short list in a panel under their own trigger."),
        ("navigation-menu-pricing-tiers-preview", "Pricing Tiers Preview", "Marketing", "A Pricing menu with three plans side by side. The middle one is marked as the popular choice."),
        ("navigation-menu-product-showcase-with-cta", "Product Showcase with CTA", "Marketing", "A Products menu with three products on one side and a panel on the other that asks you to begin."),
        ("navigation-menu-resources-with-lead-magnets", "Resources with Lead Magnets", "Marketing", "A Resources menu of three links beside a featured guide to download and a webinar to sign up for."),
        ("navigation-menu-simple-navigation", "Simple Navigation", "Standard", "The ordinary site menu: two items that open three links each, and one plain link."),
        ("navigation-menu-tabbed-mega-menu", "Tabbed Mega Menu", "Complex", "A Products menu with three tabs inside it. Each tab lists three products, and a line of help sits under them."),
    ],
    source: include_str!("navigation_menu.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "navigation-menu-case-studies-and-testimonials" => navigation_menu_case_studies_and_testimonials().into_any(),
        "navigation-menu-dashboard-style-with-stats" => navigation_menu_dashboard_style_with_stats().into_any(),
        "navigation-menu-feature-cards-with-icons" => navigation_menu_feature_cards_with_icons().into_any(),
        "navigation-menu-feature-categories" => navigation_menu_feature_categories().into_any(),
        "navigation-menu-feature-grid-layout" => navigation_menu_feature_grid_layout().into_any(),
        "navigation-menu-feature-sections-with-headers" => navigation_menu_feature_sections_with_headers().into_any(),
        "navigation-menu-features-with-badges" => navigation_menu_features_with_badges().into_any(),
        "navigation-menu-full-mega-menu" => navigation_menu_full_mega_menu().into_any(),
        "navigation-menu-industry-solutions" => navigation_menu_industry_solutions().into_any(),
        "navigation-menu-mixed-content-types" => navigation_menu_mixed_content_types().into_any(),
        "navigation-menu-mixed-links-and-dropdowns" => navigation_menu_mixed_links_and_dropdowns().into_any(),
        "navigation-menu-multi-level-nested-navigation" => navigation_menu_multi_level_nested_navigation().into_any(),
        "navigation-menu-navigation-with-descriptions" => navigation_menu_navigation_with_descriptions().into_any(),
        "navigation-menu-navigation-with-icons" => navigation_menu_navigation_with_icons().into_any(),
        "navigation-menu-navigation-without-viewport" => navigation_menu_navigation_without_viewport().into_any(),
        "navigation-menu-pricing-tiers-preview" => navigation_menu_pricing_tiers_preview().into_any(),
        "navigation-menu-product-showcase-with-cta" => navigation_menu_product_showcase_with_cta().into_any(),
        "navigation-menu-resources-with-lead-magnets" => navigation_menu_resources_with_lead_magnets().into_any(),
        "navigation-menu-simple-navigation" => navigation_menu_simple_navigation().into_any(),
        "navigation-menu-tabbed-mega-menu" => navigation_menu_tabbed_mega_menu().into_any(),
        _ => ().into_any(),
    }
}

// <navigation-menu-case-studies-and-testimonials>
fn navigation_menu_case_studies_and_testimonials() -> impl IntoView {
    let stories = [
        ("Vercel", "“We shipped our redesign in half the time.”", "Head of Design"),
        ("Stripe", "“The components are accessible out of the box.”", "Staff Engineer"),
        ("Airbnb", "“One theme, every product. It just works.”", "Design Systems Lead"),
        ("Shopify", "“Our team stopped rebuilding the same dialog.”", "Engineering Manager"),
    ];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Success Stories"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="grid w-[520px] max-w-full gap-2 md:grid-cols-2">
                            {stories
                                .map(|(company, quote, person)| view! {
                                    <li>
                                        <NavigationMenuLink href="#">
                                            <div class="flex flex-col gap-2 text-sm">
                                                <div class="flex items-center gap-2">
                                                    <Avatar class="size-6">
                                                        <AvatarImage alt="" src=format!("https://avatar.vercel.sh/{company}") />
                                                        <AvatarFallback>{&company[..1]}</AvatarFallback>
                                                    </Avatar>
                                                    <span class="font-medium">{company}</span>
                                                    <span class="ms-auto flex text-amber-500 [&_svg]:size-3 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars">
                                                        {(0..5).map(|_| view! { <Icon d=STAR /> }).collect_view()}
                                                    </span>
                                                </div>
                                                <p class="text-muted-foreground">{quote}</p>
                                                <p class="text-xs text-muted-foreground">{person}</p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-case-studies-and-testimonials>

// <navigation-menu-dashboard-style-with-stats>
fn navigation_menu_dashboard_style_with_stats() -> impl IntoView {
    let stats = [("Active Users", "8,432"), ("Revenue", "$45.2k"), ("Conversions", "3.2%"), ("Bounce Rate", "41%")];
    let reports = [
        ("Overview", "Everything at a glance."),
        ("Real-time", "Who is here right now."),
        ("Acquisition", "Where visitors come from."),
        ("Retention", "Who comes back, and when."),
    ];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Analytics"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="flex w-[520px] max-w-full flex-col gap-3">
                            <dl class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                                {stats
                                    .map(|(name, value)| view! {
                                        <div class="rounded-lg bg-muted/60 p-2">
                                            <dt class="text-xs text-muted-foreground">{name}</dt>
                                            <dd class="text-lg font-semibold tabular-nums">{value}</dd>
                                        </div>
                                    })
                                    .collect_view()}
                            </dl>
                            <ul class="grid gap-1 sm:grid-cols-2">{reports.map(plain).collect_view()}</ul>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-dashboard-style-with-stats>

// <navigation-menu-feature-cards-with-icons>
fn navigation_menu_feature_cards_with_icons() -> impl IntoView {
    let features = [
        (ZAP, "Fast by default", "Pages load before you notice."),
        (SHIELD, "Secure", "Encrypted in transit and at rest."),
        (USERS, "Built for teams", "Roles, reviews and shared spaces."),
        (CHART_COLUMN, "Analytics", "See what people use, and how."),
        (GLOBE, "Global", "Served from a region near you."),
        (CODE, "Open API", "Everything the app does, by request."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Platform Features"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="grid w-[520px] max-w-full gap-1 md:grid-cols-2">{features.map(row).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-feature-cards-with-icons>

// <navigation-menu-feature-categories>
fn navigation_menu_feature_categories() -> impl IntoView {
    let categories = [
        ("Marketing", [("Campaigns", "Plan and send them."), ("Landing pages", "Build one in an afternoon.")]),
        ("Sales", [("Pipeline", "Every deal in one view."), ("Quotes", "Price it and send it.")]),
        ("Support", [("Help center", "Answers people find themselves."), ("Inbox", "One place for every request.")]),
        ("Product", [("Roadmaps", "Say what's next."), ("Feedback", "Hear what people want.")]),
        ("Engineering", [("Deploys", "Ship on every merge."), ("Monitoring", "Know before your users do.")]),
        ("Finance", [("Invoices", "Bill on time."), ("Reports", "Close the month faster.")]),
    ];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Solutions"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[560px] max-w-full gap-4 md:grid-cols-2">
                            {categories
                                .map(|(heading, links)| view! {
                                    <div>
                                        <p class="px-2 pb-1 text-xs font-medium uppercase tracking-wider text-muted-foreground">{heading}</p>
                                        <ul>{links.map(plain).collect_view()}</ul>
                                    </div>
                                })
                                .collect_view()}
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-feature-categories>

// <navigation-menu-feature-grid-layout>
fn navigation_menu_feature_grid_layout() -> impl IntoView {
    let tools = [
        (TERMINAL, "CLI", "Everything from your shell."),
        (CODE, "SDKs", "Typed clients for six languages."),
        (PACKAGE, "Packages", "Host and version your own."),
        (DATABASE, "Database", "Postgres, managed."),
        (SERVER, "Functions", "Code that runs on request."),
        (CLOUD, "Storage", "Files, close to your users."),
        (SHIELD, "Auth", "Sign-in you don't build."),
        (BELL, "Webhooks", "Hear about every event."),
        (BOOK_OPEN, "Docs", "Guides and a full reference."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Developer Tools"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="grid w-[640px] max-w-full gap-1 md:grid-cols-3">{tools.map(row).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-feature-grid-layout>

// <navigation-menu-feature-sections-with-headers>
fn navigation_menu_feature_sections_with_headers() -> impl IntoView {
    let sections = [
        ("Team Tools", [("Chat", "Talk where the work is."), ("Meetings", "Notes that write themselves.")]),
        ("Project Tools", [("Boards", "Move work across columns."), ("Timelines", "See what depends on what.")]),
        ("Management", [("Goals", "What the quarter is for."), ("Workload", "Who has room, who doesn't.")]),
    ];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Collaboration"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[600px] max-w-full gap-4 md:grid-cols-3">
                            {sections
                                .map(|(heading, links)| view! {
                                    <div>
                                        <p class="px-2 pb-1 text-xs font-medium uppercase tracking-wider text-muted-foreground">{heading}</p>
                                        <ul>{links.map(plain).collect_view()}</ul>
                                    </div>
                                })
                                .collect_view()}
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-feature-sections-with-headers>

// <navigation-menu-features-with-badges>
fn navigation_menu_features_with_badges() -> impl IntoView {
    let news = [
        (SPARKLES, "Assistant", "Ask for a draft, get one.", "New"),
        (BOT, "Automations", "Rules that run themselves.", "Beta"),
        (PALETTE, "Themes", "Your colors, everywhere.", "New"),
        (CHART_COLUMN, "Insights", "Trends you didn't ask for.", "Preview"),
        (USERS, "Guest access", "Share without adding a seat.", "Pro"),
        (LAYERS, "Templates", "Start from a good example.", "Beta"),
    ];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"What's New"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="grid w-[560px] max-w-full gap-1 md:grid-cols-2">
                            {news
                                .map(|(icon, title, text, tag)| view! {
                                    <li>
                                        <NavigationMenuLink href="#">
                                            <div class="flex gap-3">
                                                <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                                                <div class="flex flex-col gap-1 text-sm">
                                                    <div class="flex items-center gap-2 font-medium leading-none">{title}<Badge variant=BadgeVariant::Secondary>{tag}</Badge></div>
                                                    <div class="text-muted-foreground">{text}</div>
                                                </div>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-features-with-badges>

// <navigation-menu-full-mega-menu>
fn navigation_menu_full_mega_menu() -> impl IntoView {
    let columns = [
        ("Features", [("Analytics", "Know what's working."), ("Automation", "Stop doing it by hand."), ("Integrations", "Works with what you have.")]),
        ("Resources", [("Documentation", "Guides and a reference."), ("Blog", "What we're thinking about."), ("Community", "Ask, answer, show off.")]),
        ("Company", [("About", "Who we are."), ("Careers", "Come and work with us."), ("Contact", "Say hello.")]),
    ];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Platform"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="flex w-[680px] max-w-full flex-col gap-3">
                            <div class="grid gap-4 md:grid-cols-3">
                                {columns
                                    .map(|(heading, links)| view! {
                                        <div>
                                            <p class="px-2 pb-1 text-xs font-medium uppercase tracking-wider text-muted-foreground">{heading}</p>
                                            <ul>{links.map(plain).collect_view()}</ul>
                                        </div>
                                    })
                                    .collect_view()}
                            </div>
                            <div class="flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3">
                                <Button variant=Variant::Ghost size=Size::Sm><Icon d=PLAY />"Watch Tutorial"</Button>
                                <Button size=Size::Sm>"Contact Sales"</Button>
                            </div>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-full-mega-menu>

// <navigation-menu-industry-solutions>
fn navigation_menu_industry_solutions() -> impl IntoView {
    let industries = [
        (SHOPPING_BAG, "Retail", "Stores, online and off."),
        (HEART, "Healthcare", "Private by design."),
        (LANDMARK, "Finance", "Audited and compliant."),
        (BOOK_OPEN, "Education", "For schools and courses."),
        (BUILDING, "Real estate", "Listings to closings."),
        (BRIEFCASE, "Agencies", "Many clients, one login."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Industries"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="w-[640px] max-w-full">
                            <p class="px-2 pb-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">"Solutions by industry"</p>
                            <ul class="grid gap-1 md:grid-cols-3">{industries.map(row).collect_view()}</ul>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-industry-solutions>

// <navigation-menu-mixed-content-types>
fn navigation_menu_mixed_content_types() -> impl IntoView {
    let solutions = [
        ("For startups", "Go from idea to launch.", Some("Popular")),
        ("For enterprise", "Security and scale.", None),
        ("For agencies", "Every client in one place.", Some("New")),
        ("For developers", "An API for all of it.", None),
    ];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Solutions"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[680px] max-w-full gap-3 md:grid-cols-[1fr_14rem]">
                            <ul class="grid gap-1 sm:grid-cols-2">
                                {solutions
                                    .map(|(title, text, tag)| view! {
                                        <li>
                                            <NavigationMenuLink href="#">
                                                <div class="flex flex-col gap-1 text-sm">
                                                    <div class="flex items-center gap-2 font-medium leading-none">
                                                        {title}
                                                        {tag.map(|tag| view! { <Badge variant=BadgeVariant::Secondary>{tag}</Badge> })}
                                                    </div>
                                                    <div class="text-muted-foreground">{text}</div>
                                                </div>
                                            </NavigationMenuLink>
                                        </li>
                                    })
                                    .collect_view()}
                            </ul>
                            <div class="flex flex-col gap-2">
                                <div class="rounded-lg bg-muted/60 p-3 text-sm">
                                    <p class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Webinar"</p>
                                    <p class="mt-1 font-medium">"Scaling a design system"</p>
                                    <p class="text-muted-foreground">"Thursday, 10:00 AM"</p>
                                </div>
                                <div class="flex flex-col gap-2 rounded-lg border border-border p-3 text-sm">
                                    <p class="font-medium">"Start Building"</p>
                                    <Button size=Size::Sm>"Get Started"</Button>
                                </div>
                            </div>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-mixed-content-types>

// <navigation-menu-mixed-links-and-dropdowns>
fn navigation_menu_mixed_links_and_dropdowns() -> impl IntoView {
    let products = [("Analytics", "Know what's working."), ("Automation", "Stop doing it by hand."), ("Reports", "Share what you found.")];
    let support = [("Help center", "Answers to common questions."), ("Contact us", "Talk to a person."), ("Status", "Is it us or is it you?")];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-64 max-w-full">{products.map(plain).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink href="#" class=NAVIGATION_MENU_TRIGGER>"Pricing"</NavigationMenuLink>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Support"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-64 max-w-full">{support.map(plain).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink href="#" class=NAVIGATION_MENU_TRIGGER>"About"</NavigationMenuLink>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-mixed-links-and-dropdowns>

// <navigation-menu-multi-level-nested-navigation>
fn navigation_menu_multi_level_nested_navigation() -> impl IntoView {
    let areas = [
        ("Development", [("Frontend", ["Components", "Themes"]), ("Backend", ["Functions", "Queues"])]),
        ("Infrastructure", [("Compute", ["Servers", "Containers"]), ("Data", ["Databases", "Storage"])]),
    ];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[520px] max-w-full gap-4 md:grid-cols-2">
                            {areas
                                .map(|(area, groups)| view! {
                                    <div>
                                        <p class="px-2 pb-1 text-sm font-semibold">{area}</p>
                                        {groups
                                            .map(|(group, links)| view! {
                                                <p class="px-2 pt-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">{group}</p>
                                                <ul class="ms-2 border-s border-border ps-1">
                                                    {links.map(|link| view! { <li><NavigationMenuLink href="#">{link}</NavigationMenuLink></li> }).collect_view()}
                                                </ul>
                                            })
                                            .collect_view()}
                                    </div>
                                })
                                .collect_view()}
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-multi-level-nested-navigation>

// <navigation-menu-navigation-with-descriptions>
fn navigation_menu_navigation_with_descriptions() -> impl IntoView {
    let resources = [
        (BOOK_OPEN, "Documentation", "Start here: setup, concepts and a full reference."),
        (FILE_TEXT, "Guides and Tutorials", "Step-by-step walks through common tasks."),
        (VIDEO, "Video Courses", "Watch it built from an empty folder."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Resources"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-80 max-w-full">{resources.map(row).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-navigation-with-descriptions>

// <navigation-menu-navigation-with-icons>
fn navigation_menu_navigation_with_icons() -> impl IntoView {
    let features = [(COMPONENT, "Components"), (GAUGE, "Performance"), (SHIELD, "Security"), (ACCESSIBILITY, "Accessibility")];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Features"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-56 max-w-full">
                            {features
                                .map(|(icon, title)| view! {
                                    <li>
                                        <NavigationMenuLink href="#" class="flex-row items-center gap-2 [&_svg]:size-4 [&_svg]:text-muted-foreground">
                                            <Icon d=icon />
                                            {title}
                                        </NavigationMenuLink>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-navigation-with-icons>

// <navigation-menu-navigation-without-viewport>
fn navigation_menu_navigation_without_viewport() -> impl IntoView {
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-48 max-w-full">{["Analytics", "Automation", "Reports"].map(|title| view! { <li><NavigationMenuLink href="#">{title}</NavigationMenuLink></li> }).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Company"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-48 max-w-full">{["About", "Careers", "Contact"].map(|title| view! { <li><NavigationMenuLink href="#">{title}</NavigationMenuLink></li> }).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-navigation-without-viewport>

// <navigation-menu-pricing-tiers-preview>
fn navigation_menu_pricing_tiers_preview() -> impl IntoView {
    let tiers = [
        ("Starter", "$9", "For one person getting going.", false),
        ("Professional", "$29", "For a team that ships weekly.", true),
        ("Enterprise", "Custom", "For the whole company.", false),
    ];
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Pricing"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="grid w-[560px] max-w-full gap-2 md:grid-cols-3">
                            {tiers
                                .map(|(name, price, text, popular)| view! {
                                    <li>
                                        <NavigationMenuLink href="#" class=if popular { "h-full border border-primary" } else { "h-full border border-border" }>
                                            <div class="flex flex-col gap-1 text-sm">
                                                <div class="flex items-center justify-between gap-2 font-medium">
                                                    {name}
                                                    {popular.then(|| view! { <Badge>"Popular"</Badge> })}
                                                </div>
                                                <div class="text-2xl font-semibold tabular-nums">{price}</div>
                                                <div class="text-muted-foreground">{text}</div>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-pricing-tiers-preview>

// <navigation-menu-product-showcase-with-cta>
fn navigation_menu_product_showcase_with_cta() -> impl IntoView {
    let products = [
        (SPARKLES, "AI Studio", "Build and test prompts with your team."),
        (BOT, "Automation Suite", "Workflows that run while you sleep."),
        (PIE_CHART, "Analytics Pro", "Dashboards your whole company reads."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[600px] max-w-full gap-3 md:grid-cols-[1fr_15rem]">
                            <ul>{products.map(row).collect_view()}</ul>
                            <div class="flex flex-col justify-between gap-3 rounded-lg bg-muted/60 p-4 text-sm">
                                <div>
                                    <p class="font-semibold">"Get Started"</p>
                                    <p class="text-muted-foreground">"Try every product free for 14 days."</p>
                                </div>
                                <div class="flex flex-col gap-2">
                                    <Button size=Size::Sm>"Start Free Trial"</Button>
                                    <Button variant=Variant::Outline size=Size::Sm>"Book a Demo"</Button>
                                </div>
                            </div>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-product-showcase-with-cta>

// <navigation-menu-resources-with-lead-magnets>
fn navigation_menu_resources_with_lead_magnets() -> impl IntoView {
    let resources = [
        (BOOK_OPEN, "Documentation", "Everything, written down."),
        (VIDEO, "Video Tutorials", "Short lessons, one idea each."),
        (NEWSPAPER, "Blog", "News and how we work."),
    ];
    let row = |(icon, title, text): (&'static str, &'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex gap-3">
                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="text-muted-foreground">{text}</div>
                    </div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Resources"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="grid w-[600px] max-w-full gap-3 md:grid-cols-2">
                            <ul>{resources.map(row).collect_view()}</ul>
                            <div class="flex flex-col gap-2">
                                <div class="flex flex-col gap-2 rounded-lg bg-muted/60 p-3 text-sm">
                                    <p class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Featured guide"</p>
                                    <p class="font-medium">"The design system handbook"</p>
                                    <Button variant=Variant::Outline size=Size::Sm>"Download Free"</Button>
                                </div>
                                <div class="flex flex-col gap-2 rounded-lg border border-border p-3 text-sm">
                                    <p class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Webinar"</p>
                                    <p class="font-medium">"Accessible forms, live"</p>
                                    <Button size=Size::Sm>"Save My Seat"</Button>
                                </div>
                            </div>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-resources-with-lead-magnets>

// <navigation-menu-simple-navigation>
fn navigation_menu_simple_navigation() -> impl IntoView {
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-48 max-w-full">{["Analytics", "Automation", "Reports"].map(|title| view! { <li><NavigationMenuLink href="#">{title}</NavigationMenuLink></li> }).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Solutions"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ul class="w-48 max-w-full">{["For startups", "For enterprise", "For agencies"].map(|title| view! { <li><NavigationMenuLink href="#">{title}</NavigationMenuLink></li> }).collect_view()}</ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink href="#" class=NAVIGATION_MENU_TRIGGER>"Pricing"</NavigationMenuLink>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-simple-navigation>

// <navigation-menu-tabbed-mega-menu>
fn navigation_menu_tabbed_mega_menu() -> impl IntoView {
    let kinds = [
        ("Web", [("Sites", "Fast pages on your domain."), ("Storefront", "Sell from day one."), ("Forms", "Collect answers anywhere.")]),
        ("Mobile", [("iOS", "Native, from one codebase."), ("Android", "The same, on Android."), ("Push", "Messages people open.")]),
        ("Infrastructure", [("Compute", "Servers that scale themselves."), ("Database", "Postgres, managed."), ("Storage", "Files, close to your users.")]),
    ];
    let plain = |(title, text): (&'static str, &'static str)| view! {
        <li>
            <NavigationMenuLink href="#">
                <div class="flex flex-col gap-1 text-sm">
                    <div class="font-medium leading-none">{title}</div>
                    <div class="text-muted-foreground">{text}</div>
                </div>
            </NavigationMenuLink>
        </li>
    };
    view! {
        <NavigationMenu>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Products"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <div class="flex w-[440px] max-w-full flex-col gap-2">
                            <Tabs default_value="Web">
                                <TabsList>
                                    {kinds.map(|(kind, _)| view! { <TabsTrigger value=kind>{kind}</TabsTrigger> }).collect_view()}
                                </TabsList>
                                {kinds
                                    .map(|(kind, products)| view! {
                                        <TabsContent value=kind>
                                            <ul>{products.map(plain).collect_view()}</ul>
                                        </TabsContent>
                                    })
                                    .collect_view()}
                            </Tabs>
                            <p class="border-t border-border px-2 pt-2 text-xs text-muted-foreground">"Not sure which one you need? Talk to us."</p>
                        </div>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </navigation-menu-tabbed-mega-menu>
