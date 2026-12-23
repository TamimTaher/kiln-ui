use crate::icons::*;
use crate::site::Doc;
use crate::ui::limelight_nav::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "limelight-nav",
    group: "Navigation",
    title: "Limelight Nav",
    icon: crate::icons::NAV_LIMELIGHT,
    summary: "An icon nav bar with a light on its top edge that slides to the chosen item and casts a cone of light onto it.",
    intro: "Limelight Nav is a row of icons with a light along its top edge. The light slides over to the item you choose and shines a cone down onto it, while the other icons dim to 40 percent. It suits a short bar of three to six icons, such as an app's main sections or a dashboard's views. When the items need their names in view, use Menu Dock. For panels that swap in place under the bar, use Tabs.",
    file: "src/ui/limelight_nav.rs",
    source: include_str!("../ui/limelight_nav.rs"),
    depends: &["dialog", "popover"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::limelight_nav::*;

view! {
    <LimelightNav label="Main" default_value="home">
        <LimelightNavItem value="home" attr:aria-label="Home"><Icon d=HOUSE /></LimelightNavItem>
        <LimelightNavItem value="search" attr:aria-label="Search"><Icon d=SEARCH /></LimelightNavItem>
    </LimelightNav>
}"#,
    a11y: "LimelightNav renders a `nav` landmark, so give it a `label` that says which navigation it is, such as Main or Views. Every item is a button, or a link with `href`, with its own place in the tab order, and the arrow keys, Home and End also move between items, skipping disabled ones. Moving focus never moves the light, which waits for Enter, or Space on a button. The lit item gets `aria-current`, set to page on a link and to true on a button, and an icon-only item needs an `attr:aria-label` of its own.",
    keys: &[
        ("Tab", "Moves focus to the next item, and from the last one out of the nav."),
        ("Shift+Tab", "Moves focus to the previous item, and from the first one out of the nav."),
        ("ArrowRight", "Moves focus to the next item, and from the last one back to the first. In a right-to-left layout, moves to the previous item."),
        ("ArrowLeft", "Moves focus to the previous item, and from the first one to the last. In a right-to-left layout, moves to the next item."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
        ("Enter", "Chooses the focused item and moves the light to it, following the link when the item is one."),
        ("Space", "Chooses the focused item when it is a button. A link ignores it."),
    ],
    demos: &[
        ("labels", "Labels", "Home, Explore, Likes and Chats, each an icon over a short word, with Explore lit at first. The bar is taller to fit the words, the word dims and brightens with its icon, and since it names the item there is no `aria-label`. Pick labels when an icon alone could be misread, like a heart that might mean likes or saved."),
        ("controlled", "Controlled", "Four icons for the views List, Map, Photos and Reviews, with Map lit at first and a line under the bar naming the view on show. The view lives in a signal passed as `value`. Control the bar when something else on the page depends on the choice."),
        ("links", "Links", "A site's four pages in a pill-shaped bar, each LimelightNavItem a link through `href`, with its href as its value. Docs starts lit, and a click both follows the link and moves the light. In an app, set `value` from the current route so the light is right after a reload or the back button."),
    ],
    demo_source: include_str!("limelight_nav.rs"),
    render,
    api: &[
        (
            "LimelightNav",
            &[
                ("value", "Option<RwSignal<String>>", "None", "The lit item's value, when you keep it."),
                ("default_value", "String", "\"\"", "The item lit at first."),
                ("label", "Option<String>", "None", "The landmark's name."),
            ],
        ),
        (
            "LimelightNavItem",
            &[
                ("value", "String", "required", "The nav's value when it's lit."),
                ("disabled", "bool", "false", "Dimmed and skipped by the arrow keys."),
                ("href", "Option<String>", "None", "Makes it a link."),
            ],
        ),
    ],
};

demos!(hero, labels, controlled, links);

// <hero>
fn hero() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "Notifications", "notifications"), (USER, "Profile", "profile"), (SETTINGS, "Settings", "settings")];
    view! {
        <LimelightNav label="Main" default_value="home">
            {items
                .map(|(icon, label, value)| view! { <LimelightNavItem value=value attr:aria-label=label><Icon d=icon /></LimelightNavItem> })
                .collect_view()}
        </LimelightNav>
    }
}
// </hero>

// <labels>
fn labels() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (COMPASS, "Explore", "explore"), (HEART, "Likes", "likes"), (MESSAGE_CIRCLE, "Chats", "chats")];
    view! {
        <LimelightNav label="App" class="h-18" default_value="explore">
            {items
                .map(|(icon, label, value)| {
                    view! {
                        <LimelightNavItem value=value class="w-20 flex-col gap-1 px-2 pt-4 pb-2 [&_svg]:size-5!">
                            <Icon d=icon />
                            <span class="text-xs font-medium">{label}</span>
                        </LimelightNavItem>
                    }
                })
                .collect_view()}
        </LimelightNav>
    }
}
// </labels>

// <controlled>
fn controlled() -> impl IntoView {
    let views = [(LIST, "List", "list"), (MAP, "Map", "map"), (IMAGE, "Photos", "photos"), (STAR, "Reviews", "reviews")];
    let view_value = RwSignal::new("map".to_string());
    let current = move || view_value.with(|v| views.iter().find(|i| i.2 == v.as_str()).map_or("list", |i| i.1).to_lowercase());
    view! {
        <div class="flex flex-col items-center gap-4">
            <LimelightNav label="Views" value=view_value>
                {views
                    .map(|(icon, label, value)| view! { <LimelightNavItem value=value attr:aria-label=label><Icon d=icon /></LimelightNavItem> })
                    .collect_view()}
            </LimelightNav>
            <p aria-live="polite" class="text-sm text-muted-foreground">{move || format!("Showing the {} view", current())}</p>
        </div>
    }
}
// </controlled>

// <links>
fn links() -> impl IntoView {
    let pages = [("#home", HOUSE, "Home"), ("#docs", BOOK_OPEN, "Docs"), ("#code", CODE, "Code"), ("#contact", MAIL, "Contact")];
    view! {
        <LimelightNav label="Site" class="rounded-full px-3" default_value="#docs">
            {pages
                .map(|(href, icon, label)| view! { <LimelightNavItem value=href href=href attr:aria-label=label><Icon d=icon /></LimelightNavItem> })
                .collect_view()}
        </LimelightNav>
    }
}
// </links>
