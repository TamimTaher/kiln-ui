use crate::icons::*;
use crate::site::Doc;
use crate::ui::bottom_navigation::*;
use crate::ui::button::*;
use crate::ui::motion_highlight::{MotionHighlight, MotionHighlightItem};
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bottom-navigation",
    group: "Navigation",
    title: "Bottom Navigation",
    icon: crate::icons::NAV_BOTTOM_NAV,
    summary: "A mobile tab bar that keeps three to five sections at the bottom of the screen, with badges and room for the home indicator.",
    intro: "Bottom navigation keeps the three to five main sections of a phone app in a bar along the bottom of the screen, where a thumb reaches them, and lights up the one you're in. Each item is an icon over a short label, and the bar pads itself clear of the iPhone home indicator. On a wide screen the same destinations belong in a Sidebar. To switch between views inside one screen, such as posts and replies on a profile, use Tabs.",
    file: "src/ui/bottom_navigation.rs",
    source: include_str!("../ui/bottom_navigation.rs"),
    depends: &["dialog", "dropdown-menu", "popover"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::bottom_navigation::*;

view! {
    <BottomNavigation default_value="home">
        <BottomNavigationContent value="home">"Your feed"</BottomNavigationContent>
        <BottomNavigationContent value="profile">"Your profile"</BottomNavigationContent>
        <BottomNavigationList>
            <BottomNavigationItem value="home">
                <BottomNavigationItemIcon><Icon d=HOUSE /></BottomNavigationItemIcon>
                <BottomNavigationItemLabel>"Home"</BottomNavigationItemLabel>
            </BottomNavigationItem>
            <BottomNavigationItem value="profile">
                <BottomNavigationItemIcon><Icon d=USER /></BottomNavigationItemIcon>
                <BottomNavigationItemLabel>"Profile"</BottomNavigationItemLabel>
            </BottomNavigationItem>
        </BottomNavigationList>
    </BottomNavigation>
}"#,
    a11y: "BottomNavigationList is a tab list named Main, and its `label` takes another name. Each item is a tab that reports `aria-selected`, and the open section is a tab panel labeled by its item. Only the selected item is in the tab order, so Tab can't reach a bar with no section selected. The arrow keys move along it, opening each section they land on and skipping disabled items. The icon is hidden from screen readers, so every item needs a visible label or an `attr:aria-label`.",
    keys: &[
        ("Tab", "From outside the bar, moves focus to the selected item. From an item, moves focus out of the bar to the next focusable element."),
        ("ArrowRight", "Moves focus to the next item and opens its section."),
        ("ArrowLeft", "Moves focus to the previous item and opens its section."),
        ("Home", "Moves focus to the first item and opens its section."),
        ("End", "Moves focus to the last item and opens its section."),
        ("Enter", "Opens the focused item's section, and follows the link when the item is one. This is how an item gets selected when `manual` is on."),
        ("Space", "Opens the focused item's section when the item is a button."),
    ],
    demos: &[
        ("animated", "Animated bar", "The active highlight follows tab selection. Scroll the feed to minimize the bar or slide it away, then scroll back to restore it."),
        ("controlled", "Controlled", "The open section lives in the demo's own signal. It goes in as `value`, and the line above the frame prints it, starting at home. Control the bar when something besides a tap picks the section, such as the current route or a back button. If only taps change it, `default_value` is less code."),
        ("disabled", "Disabled", "Profile has `disabled` on its BottomNavigationItem, so it fades, ignores taps and drops out of both the tab order and the arrow keys, while Home, Search and News switch as usual. Disable an item when its section exists but can't open yet, such as a profile before sign-in, so the other icons keep their places."),
        ("icon_only", "Icon only", "The same four sections with no visible labels, each BottomNavigationItem named by an `attr:aria-label` that matches its section. With no label beside it, each icon draws at 20 pixels instead of 16. Keep this for icons nobody has to guess, like home and search, because sighted people get no words to go on."),
        ("root_provider", "Root provider", "The bar's state is a signal made outside it. The Go to Profile button above the frame sets it to switch sections, and the readout beside it follows. Use this when a control outside the bar, like a header button or a notification, has to move it."),
        ("with_badge", "With badge", "News carries a red count of 3 on the corner of its bell, a small destructive badge positioned inside BottomNavigationItemIcon. Keep a badge for the one section with unread work. The icon wrapper is hidden from screen readers, so the item's label, News, 3 unread, carries the count for them instead."),
        ("with_links", "With links", "Each item is a link through `href`, so a tap changes the URL hash as well as the section. With `manual` on, the arrow keys only move focus and Enter follows the focused link. The selection starts from `default_value` and never reads the URL, so in an app set `value` from the current path."),
    ],
    demo_source: include_str!("bottom_navigation.rs"),
    render,
    api: &[
        (
            "BottomNavigation",
            &[
                ("value", "Option<RwSignal<String>>", "None", "The open section's value, when you keep it."),
                ("default_value", "String", "\"\"", "The section open at first."),
                ("manual", "bool", "false", "The arrow keys only move focus; Enter opens a section."),
            ],
        ),
        ("BottomNavigationList", &[("label", "String", "\"Main\"", "The tab list's name."), ("class", "String", "\"\"", "`static` keeps it in the flow instead of fixed to the screen.")]),
        (
            "BottomNavigationItem",
            &[
                ("value", "String", "required", "The section it opens."),
                ("disabled", "bool", "false", "Faded, and out of the tab order and the arrow keys."),
                ("href", "Option<String>", "None", "Makes it a link."),
            ],
        ),
        ("BottomNavigationContent", &[("value", "String", "required", "The section it belongs to.")]),
        ("BottomNavigationItemIcon / BottomNavigationItemLabel", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, controlled, disabled, icon_only, root_provider, with_badge, with_links);

// <animated>
fn animated() -> impl IntoView {
    let selection = RwSignal::new("inbox".to_string());
    let scrolled = RwSignal::new(false);
    let behavior = RwSignal::new("minimize".to_string());
    let previous = StoredValue::new(0_i32);
    let on_scroll = move |event: leptos::ev::Event| {
        let view = event_target::<web_sys::HtmlElement>(&event);
        let next = view.scroll_top();
        if next < 6 || next < previous.get_value() {
            scrolled.set(false);
        } else if next > previous.get_value() {
            scrolled.set(true);
        }
        previous.set_value(next);
    };
    let hide = move || scrolled.get() && behavior.with(|mode| mode == "hide");
    let shrink = move || scrolled.get() && behavior.with(|mode| mode == "minimize");
    view! {
        <div class="grid w-full max-w-xs gap-3">
            <div class="relative isolate overflow-hidden rounded-xl border bg-card">
                <BottomNavigation value=selection class="relative min-h-0">
                    <div role="region" aria-label="Activity list" tabindex="0" class="h-60 overflow-y-auto p-3 pb-18" on:scroll=on_scroll>
                        {[(BELL, "Inbox", "inbox"), (FOLDER, "Projects", "projects"), (USER, "Profile", "profile")]
                            .map(|(_, label, key)| view! {
                                <BottomNavigationContent value=key>
                                    <p class="text-sm font-semibold">{label}</p>
                                    <ul class="mt-2 grid gap-2">
                                        {(1..=8).map(|index| view! { <li class="rounded-md bg-muted px-3 py-2 text-sm">{format!("{label} update {index}")}</li> }).collect_view()}
                                    </ul>
                                </BottomNavigationContent>
                            }).collect_view()}
                    </div>
                    <div data-hidden=move || hide().then_some("") data-minimized=move || shrink().then_some("")
                        data-slot="animated-bottom-nav" inert=hide
                        class="group/animated-nav absolute inset-x-2 bottom-2 z-10 rounded-xl border bg-background p-1 shadow-sm data-hidden:pointer-events-none motion-safe:data-hidden:translate-y-[calc(100%+8px)] motion-reduce:data-hidden:opacity-0 motion-safe:transition-transform motion-safe:duration-250">
                        <BottomNavigationList class="static min-h-0 rounded-lg border-0 bg-transparent p-0">
                            <MotionHighlight value=selection class="flex w-full min-w-0 items-center" highlight_class="bg-muted">
                                {[(BELL, "Inbox", "inbox"), (FOLDER, "Projects", "projects"), (USER, "Profile", "profile")]
                                    .map(|(icon, label, key)| view! {
                                        <MotionHighlightItem value=key>
                                            <BottomNavigationItem value=key attr:aria-label=label
                                                class="group/animated-nav-item min-h-9 rounded-lg focus-visible:ring-inset motion-safe:transition-transform motion-safe:active:scale-97"
                                                on:click=move |_| scrolled.set(false)>
                                                <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                                <span class="grid grid-rows-[1fr] overflow-hidden text-xs group-data-minimized/animated-nav:grid-rows-[0fr] motion-safe:transition-[grid-template-rows,opacity,filter] motion-safe:duration-250 motion-safe:group-data-minimized/animated-nav:blur-sm group-data-minimized/animated-nav:opacity-0">
                                                    <span class="min-h-0">{label}</span>
                                                </span>
                                            </BottomNavigationItem>
                                        </MotionHighlightItem>
                                    }).collect_view()}
                            </MotionHighlight>
                        </BottomNavigationList>
                    </div>
                </BottomNavigation>
            </div>
            <Select label="Scroll behavior" on_change=move |value| { scrolled.set(false); behavior.set(value); }>
                <option value="minimize">"Minimize while scrolling down"</option><option value="hide">"Hide while scrolling down"</option>
            </Select>
        </div>
    }
}
// </animated>

// <hero>
fn hero() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "News", "news"), (USER, "Profile", "profile")];
    view! {
        <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
            <BottomNavigation class="flex h-full min-h-0 flex-col" default_value="home">
                {items
                    .map(|(_, label, value)| {
                        view! {
                            <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                <span class="text-sm text-muted-foreground">{label}</span>
                            </BottomNavigationContent>
                        }
                    })
                    .collect_view()}
                <BottomNavigationList class="static bg-background">
                    {items
                        .map(|(icon, label, value)| {
                            view! {
                                <BottomNavigationItem value=value>
                                    <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                    <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                </BottomNavigationItem>
                            }
                        })
                        .collect_view()}
                </BottomNavigationList>
            </BottomNavigation>
        </div>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "News", "news"), (USER, "Profile", "profile")];
    let value = RwSignal::new("home".to_string());
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-sm text-muted-foreground">"Selected: "{move || value.get()}</p>
            <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
                <BottomNavigation class="flex h-full min-h-0 flex-col" value=value>
                    {items
                        .map(|(_, label, value)| {
                            view! {
                                <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                    <span class="text-sm text-muted-foreground">{label}</span>
                                </BottomNavigationContent>
                            }
                        })
                        .collect_view()}
                    <BottomNavigationList class="static bg-background">
                        {items
                            .map(|(icon, label, value)| {
                                view! {
                                    <BottomNavigationItem value=value>
                                        <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                        <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                    </BottomNavigationItem>
                                }
                            })
                            .collect_view()}
                    </BottomNavigationList>
                </BottomNavigation>
            </div>
        </div>
    }
}
// </controlled>

// <disabled>
fn disabled() -> impl IntoView {
    let items = [(HOUSE, "Home", "home", false), (SEARCH, "Search", "search", false), (BELL, "News", "news", false), (USER, "Profile", "profile", true)];
    view! {
        <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
            <BottomNavigation class="flex h-full min-h-0 flex-col" default_value="home">
                {items
                    .map(|(_, label, value, _)| {
                        view! {
                            <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                <span class="text-sm text-muted-foreground">{label}</span>
                            </BottomNavigationContent>
                        }
                    })
                    .collect_view()}
                <BottomNavigationList class="static bg-background">
                    {items
                        .map(|(icon, label, value, disabled)| {
                            view! {
                                <BottomNavigationItem value=value disabled=disabled>
                                    <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                    <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                </BottomNavigationItem>
                            }
                        })
                        .collect_view()}
                </BottomNavigationList>
            </BottomNavigation>
        </div>
    }
}
// </disabled>

// <icon_only>
fn icon_only() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "News", "news"), (USER, "Profile", "profile")];
    view! {
        <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
            <BottomNavigation class="flex h-full min-h-0 flex-col" default_value="home">
                {items
                    .map(|(_, label, value)| {
                        view! {
                            <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                <span class="text-sm text-muted-foreground">{label}</span>
                            </BottomNavigationContent>
                        }
                    })
                    .collect_view()}
                <BottomNavigationList class="static bg-background">
                    {items
                        .map(|(icon, label, value)| {
                            view! {
                                <BottomNavigationItem value=value attr:aria-label=label>
                                    <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                </BottomNavigationItem>
                            }
                        })
                        .collect_view()}
                </BottomNavigationList>
            </BottomNavigation>
        </div>
    }
}
// </icon_only>

// <root_provider>
fn root_provider() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "News", "news"), (USER, "Profile", "profile")];
    let navigation = RwSignal::new("home".to_string());
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <p class="text-sm text-muted-foreground">"Selected: "{move || navigation.get()}</p>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| navigation.set("profile".to_string())>"Go to Profile"</Button>
            </div>
            <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
                <BottomNavigation class="flex h-full min-h-0 flex-col" value=navigation>
                    {items
                        .map(|(_, label, value)| {
                            view! {
                                <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                    <span class="text-sm text-muted-foreground">{label}</span>
                                </BottomNavigationContent>
                            }
                        })
                        .collect_view()}
                    <BottomNavigationList class="static bg-background">
                        {items
                            .map(|(icon, label, value)| {
                                view! {
                                    <BottomNavigationItem value=value>
                                        <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                        <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                    </BottomNavigationItem>
                                }
                            })
                            .collect_view()}
                    </BottomNavigationList>
                </BottomNavigation>
            </div>
        </div>
    }
}
// </root_provider>

// <with_badge>
fn with_badge() -> impl IntoView {
    let items = [(HOUSE, "Home", "home", 0), (SEARCH, "Search", "search", 0), (BELL, "News", "news", 3), (USER, "Profile", "profile", 0)];
    view! {
        <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
            <BottomNavigation class="flex h-full min-h-0 flex-col" default_value="home">
                {items
                    .map(|(_, label, value, _)| {
                        view! {
                            <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                <span class="text-sm text-muted-foreground">{label}</span>
                            </BottomNavigationContent>
                        }
                    })
                    .collect_view()}
                <BottomNavigationList class="static bg-background">
                    {items
                        .map(|(icon, label, value, unread)| {
                            let name = if unread > 0 { format!("{label}, {unread} unread") } else { label.to_string() };
                            view! {
                                <BottomNavigationItem value=value attr:aria-label=name>
                                    <BottomNavigationItemIcon class="relative">
                                        <Icon d=icon />
                                        {(unread > 0).then(|| view! {
                                            <span class="absolute -end-2.5 -top-1.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-medium text-white tabular-nums">
                                                {unread}
                                            </span>
                                        })}
                                    </BottomNavigationItemIcon>
                                    <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                </BottomNavigationItem>
                            }
                        })
                        .collect_view()}
                </BottomNavigationList>
            </BottomNavigation>
        </div>
    }
}
// </with_badge>

// <with_links>
fn with_links() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (BELL, "News", "news"), (USER, "Profile", "profile")];
    view! {
        <div class="relative flex h-80 w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border bg-background shadow-lg">
            // Manual: the arrow keys only move focus, so they don't follow every link on the way; Enter does.
            <BottomNavigation class="flex h-full min-h-0 flex-col" default_value="home" manual=true>
                {items
                    .map(|(_, label, value)| {
                        view! {
                            <BottomNavigationContent value=value class="flex min-h-0 flex-1 items-center justify-center bg-muted">
                                <span class="text-sm text-muted-foreground">{label}</span>
                            </BottomNavigationContent>
                        }
                    })
                    .collect_view()}
                <BottomNavigationList class="static bg-background">
                    {items
                        .map(|(icon, label, value)| {
                            view! {
                                <BottomNavigationItem value=value href=format!("#{value}")>
                                    <BottomNavigationItemIcon><Icon d=icon /></BottomNavigationItemIcon>
                                    <BottomNavigationItemLabel>{label}</BottomNavigationItemLabel>
                                </BottomNavigationItem>
                            }
                        })
                        .collect_view()}
                </BottomNavigationList>
            </BottomNavigation>
        </div>
    }
}
// </with_links>
