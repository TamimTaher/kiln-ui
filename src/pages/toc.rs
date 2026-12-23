use crate::icons::*;
use crate::site::Doc;
use crate::ui::collapsible::*;
use crate::ui::select::Select;
use crate::ui::toc::*;
use crate::ui::tree_view::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "toc",
    group: "Navigation",
    title: "Table of Contents",
    icon: crate::icons::LIST,
    summary: "An outline of the headings that marks the section in view and jumps to the one picked, with scroll spy.",
    intro: "A table of contents lists the headings of a long page beside it, marks the section on screen as people scroll, and jumps to a heading when one is picked. Put it next to documentation, a long article or a policy page. For a hierarchy people open and close, with no tie to the scroll position, use a Tree View.",
    file: "src/ui/toc.rs",
    source: include_str!("../ui/toc.rs"),
    depends: &["dialog", "dropdown-menu"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::toc::*;

let items = vec![
    TocEntry { value: "intro", label: "Introduction", depth: 2 },
    TocEntry { value: "usage", label: "Usage", depth: 2 },
];
view! {
    <Toc items=items.clone()>
        <TocContent class="h-80">
            <h2 id="intro">"Introduction"</h2>
            <h2 id="usage">"Usage"</h2>
        </TocContent>
        <TocNav>
            <TocTitle>"On this page"</TocTitle>
            <TocList>
                {items.into_iter().map(|item| view! { <TocItem item=item><TocLink>{item.label}</TocLink></TocItem> }).collect_view()}
            </TocList>
        </TocNav>
    </Toc>
}"#,
    a11y: "TocNav is a `nav` landmark named by TocTitle, which renders an `<h2>`, and the active link carries `aria-current=\"location\"`, so a screen reader announces it as the current location. The links are ordinary anchors in the tab order, with no arrow keys of their own. Keep a TocTitle in every TocNav, since the landmark takes its name from it. A link scrolls to its heading but leaves focus on the link, so the next Tab continues through the outline, not into the section.",
    keys: &[
        ("Tab", "Moves focus to the next link in the outline, then on through the page."),
        ("Shift+Tab", "Moves focus to the previous link."),
        ("Enter", "On a link, scrolls straight to its heading, with no animation. Focus stays on the link."),
    ],
    demos: &[
        ("nested", "Nested", "Eight headings on two levels: Integrations has Free Blocks and Configuration under it, and API Reference has Hooks and Components. Each item's `depth` is 2 or 3, TocItem indents the third level, and the article renders those headings as `<h3>`, so the outline and the page agree. Use it when a flat list would hide which subsection belongs to which section."),
        ("root_provider", "Root provider", "The page keeps the active ids in a signal of its own, passed to Toc as `active`, and a line above the article prints them as you scroll. Use it when something outside the outline, a reading progress bar or a page header, follows the same heading. Otherwise the Toc holds the state itself."),
        ("with_collapsible", "With collapsible", "The outline folds into a button above the article that names the current heading and shows how far through the five sections you are, in a small progress ring. Opening it shows the numbered links. Use it above the article on a narrow screen, and keep a sidebar outline where the width is there."),
        ("with_hover", "With hover", "The outline sits at the article's edge as five short ticks, one per heading from Real-time Analytics to Custom PDF Reports, and widens to show the labels while the pointer is over it. The links exist only while the outline is open, so a keyboard can't reach them: open it on focus as well before you use the pattern."),
        ("with_indicator", "With indicator", "Five status sections, two of them far longer than the rest, with TocIndicator inside TocList. The bar sits along the list's edge at the active link and stretches over two links when both of their headings are on screen. Use it when the list is long enough that a bolder link alone is easy to miss."),
        ("with_rail", "With rail", "Nine headings on three levels, each on a thin rail that steps inward at every level. The active link's segment turns the primary color, so there's no TocIndicator. Use it for docs with third and fourth level headings, where indentation alone leaves a ragged edge."),
        ("with_select", "With select", "The outline as a Native Select above the article, labelled On this page. Its value follows the active heading as you scroll, and picking a section calls `scroll_to` from `use_toc`, which scrolls there smoothly. Use it where a sidebar won't fit and the outline should take as little room as possible."),
        ("with_tree_view", "With tree view", "Three sections, Guides, Core Concepts and Advanced, each with two or three subsections, shown in a Tree View. A branch opens by itself when one of its headings becomes active, and clicking a leaf scrolls the article to it. Use it for long docs where people should be able to fold away the parts they aren't reading."),
    ],
    demo_source: include_str!("toc.rs"),
    render,
    api: &[
        (
            "Toc",
            &[
                ("items", "Vec<TocEntry>", "required", "The headings: `value` (the heading's id), `label` and `depth`."),
                ("active", "Option<RwSignal<Vec<String>>>", "None", "The ids of the headings in view, when you keep them."),
            ],
        ),
        ("TocNav", &[("scroll_to_top", "bool", "false", "Adds a Scroll to top button under the outline.")]),
        ("TocItem", &[("item", "TocEntry", "required", "The heading this row links to.")]),
        ("TocScrollToTop", &[("offset", "i32", "180", "How far the article scrolls before the button shows, in px.")]),
        ("use_toc()", &[("TocState", "active, items, scroll_to(value, smooth)", "", "The outline's state, for parts outside the list.")]),
        ("TocContent / TocTitle / TocList / TocLink / TocIndicator", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, nested, root_provider, with_collapsible, with_hover, with_indicator, with_rail, with_select, with_tree_view);

// <hero>
fn hero() -> impl IntoView {
    let items = [
        ("toc-basic-introduction", "Introduction", 8),
        ("toc-basic-getting-started", "Getting Started", 7),
        ("toc-basic-installation", "Installation", 6),
        ("toc-basic-usage", "Usage", 9),
        ("toc-basic-conclusion", "Conclusion", 7),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    view! {
        <Toc class="max-w-2xl" items=entries.clone()>
            <TocContent class="h-80 pe-2">
                {items
                    .map(|(value, label, lines)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav scroll_to_top=true>
                <TocTitle>"On this page"</TocTitle>
                <TocList>
                    <TocIndicator />
                    {entries.into_iter().map(|item| view! { <TocItem item=item><TocLink>{item.label}</TocLink></TocItem> }).collect_view()}
                </TocList>
            </TocNav>
        </Toc>
    }
}
// </hero>

// <nested>
fn nested() -> impl IntoView {
    let items = [
        ("toc-nested-importance", "Importance", 2, 6),
        ("toc-nested-integrations", "Integrations", 2, 5),
        ("toc-nested-free-blocks", "Free Blocks", 3, 4),
        ("toc-nested-configuration", "Configuration", 3, 5),
        ("toc-nested-api", "API Reference", 2, 5),
        ("toc-nested-hooks", "Hooks", 3, 4),
        ("toc-nested-components", "Components", 3, 6),
        ("toc-nested-examples", "Examples", 2, 8),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, depth, _)| TocEntry { value, label, depth }).collect();
    view! {
        <Toc class="max-w-2xl" items=entries.clone()>
            <TocContent class="h-80 pe-2">
                {items
                    .map(|(value, label, depth, lines)| {
                        let bar = view! { <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div> };
                        if depth == 2 {
                            view! { <section class="flex flex-col gap-3 not-first:mt-12"><h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>{bar}</section> }.into_any()
                        } else {
                            view! { <section class="mt-6 flex flex-col gap-3"><h3 id=value class="scroll-mt-4 font-semibold">{label}</h3>{bar}</section> }.into_any()
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav>
                <TocTitle>"On this page"</TocTitle>
                <TocList>
                    {entries.into_iter().map(|item| view! { <TocItem item=item><TocLink>{item.label}</TocLink></TocItem> }).collect_view()}
                </TocList>
            </TocNav>
        </Toc>
    }
}
// </nested>

// <root_provider>
fn root_provider() -> impl IntoView {
    let items = [
        ("toc-root-introduction", "Introduction", 8),
        ("toc-root-getting-started", "Getting Started", 7),
        ("toc-root-installation", "Installation", 6),
        ("toc-root-usage", "Usage", 9),
        ("toc-root-conclusion", "Conclusion", 7),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    let active = RwSignal::new(vec![items[0].0.to_string()]);
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3">
            <p class="text-sm text-muted-foreground">
                "Active: "<span class="font-medium text-foreground">{move || active.get().join(", ")}</span>
            </p>
            <Toc items=entries.clone() active=active>
                <TocContent class="h-80 pe-2">
                    {items
                        .map(|(value, label, lines)| {
                            view! {
                                <section class="flex flex-col gap-3 not-first:mt-12">
                                    <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                    <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                                </section>
                            }
                        })
                        .collect_view()}
                </TocContent>
                <TocNav>
                    <TocTitle>"On this page"</TocTitle>
                    <TocList>
                        {entries.into_iter().map(|item| view! { <TocItem item=item><TocLink>{item.label}</TocLink></TocItem> }).collect_view()}
                    </TocList>
                </TocNav>
            </Toc>
        </div>
    }
}
// </root_provider>

// <with_collapsible>
fn with_collapsible() -> impl IntoView {
    let items = [
        ("toc-collapse-overview", "Overview", 6),
        ("toc-collapse-prerequisites", "Prerequisites", 5),
        ("toc-collapse-quick-start", "Quick Start", 14),
        ("toc-collapse-commands", "Core Commands", 10),
        ("toc-collapse-troubleshooting", "Troubleshooting", 8),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    // The ring and the label follow the first active heading.
    fn trigger() -> impl IntoView {
        let toc = use_toc();
        let at = move || {
            let first = toc.active.with(|a| a.first().cloned());
            toc.items.with_value(|i| first.and_then(|f| i.iter().position(|e| e.value == f)))
        };
        let count = toc.items.with_value(Vec::len);
        let progress = move || at().map_or(0.0, |i| (i + 1) as f64 / count as f64);
        view! {
            <CollapsibleTrigger class="group flex w-full items-center gap-2 rounded-lg border border-input bg-background px-3 py-2 text-start text-sm shadow-xs">
                <span class="relative flex size-7 items-center justify-center">
                    <svg viewBox="0 0 28 28" class="absolute inset-0 -rotate-90" aria-hidden="true">
                        <circle cx="14" cy="14" r="12.5" fill="none" stroke-width="3" class="stroke-muted" />
                        <circle
                            cx="14"
                            cy="14"
                            r="12.5"
                            fill="none"
                            stroke-width="3"
                            stroke-linecap="round"
                            pathLength="100"
                            class="stroke-primary"
                            stroke-dasharray=move || format!("{} 100", progress() * 100.0)
                        />
                    </svg>
                    <span class="text-[10px] font-medium tabular-nums">{move || at().map_or("—".to_string(), |i| (i + 1).to_string())}</span>
                </span>
                <span class="min-w-0 flex-1 truncate font-medium">
                    {move || at().map_or("On this page", |i| toc.items.with_value(|e| e[i].label))}
                </span>
                <span class="flex text-muted-foreground group-aria-expanded:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_DOWN /></span>
            </CollapsibleTrigger>
        }
    }
    view! {
        <Toc class="h-80 max-w-2xl flex-col items-stretch gap-4" items=entries.clone()>
            <Collapsible class="w-full">
                {trigger()}
                <CollapsibleContent>
                    <TocList class="mt-2">
                        {entries
                            .into_iter()
                            .enumerate()
                            .map(|(i, item)| {
                                view! {
                                    <TocItem item=item>
                                        <TocLink class="flex items-center gap-2">
                                            <span class="w-6 text-[11px] font-medium tabular-nums text-muted-foreground">{format!("{:02}", i + 1)}</span>
                                            {item.label}
                                        </TocLink>
                                    </TocItem>
                                }
                            })
                            .collect_view()}
                    </TocList>
                </CollapsibleContent>
            </Collapsible>
            <TocContent class="pe-2">
                {items
                    .map(|(value, label, lines)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
        </Toc>
    }
}
// </with_collapsible>

// <with_hover>
fn with_hover() -> impl IntoView {
    let items = [
        ("toc-hover-analytics", "Real-time Analytics", 8),
        ("toc-hover-storage", "S3 Cloud Storage", 7),
        ("toc-hover-workflow", "Workflow Automation", 9),
        ("toc-hover-salesforce", "Salesforce Sync", 6),
        ("toc-hover-reports", "Custom PDF Reports", 8),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    let open = RwSignal::new(false);
    view! {
        <Toc class="relative max-w-2xl" items=entries.clone()>
            <TocContent class="h-80 pe-10">
                {items
                    .map(|(value, label, lines)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav
                class="group/nav absolute end-0 top-1/2 z-10 w-6 -translate-y-1/2 overflow-hidden rounded-xl border border-border bg-card p-3 data-expanded:w-48 data-expanded:shadow-lg"
                attr:data-expanded=move || open.get().then_some("")
                on:pointerenter=move |_| open.set(true)
                on:pointerleave=move |_| open.set(false)
            >
                <TocTitle class="sr-only">"On this page"</TocTitle>
                <TocList class="flex flex-col gap-2 before:hidden group-data-expanded/nav:gap-0">
                    {entries
                        .into_iter()
                        .map(|item| {
                            view! {
                                <TocItem
                                    item=item
                                    class="block h-0.5 w-3 rounded-full bg-muted-foreground/30 p-0 data-active:bg-foreground group-data-expanded/nav:h-auto group-data-expanded/nav:w-auto group-data-expanded/nav:bg-transparent"
                                >
                                    <Show when=move || open.get()>
                                        <TocLink class="truncate px-1 py-0.5 text-xs">{item.label}</TocLink>
                                    </Show>
                                </TocItem>
                            }
                        })
                        .collect_view()}
                </TocList>
            </TocNav>
        </Toc>
    }
}
// </with_hover>

// <with_indicator>
fn with_indicator() -> impl IntoView {
    let items = [
        ("toc-status-validation", "Validation Pending", 5),
        ("toc-status-uploading", "Asset Uploading", 16),
        ("toc-status-sync", "Server Sync Active", 5),
        ("toc-status-ci", "CI/CD Running", 16),
        ("toc-status-db", "DB Connection Stable", 6),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    view! {
        <Toc class="max-w-2xl" items=entries.clone()>
            <TocContent class="h-80 pe-2">
                {items
                    .map(|(value, label, lines)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav>
                <TocTitle>"On this page"</TocTitle>
                <TocList>
                    <TocIndicator />
                    {entries.into_iter().map(|item| view! { <TocItem item=item><TocLink>{item.label}</TocLink></TocItem> }).collect_view()}
                </TocList>
            </TocNav>
        </Toc>
    }
}
// </with_indicator>

// <with_rail>
fn with_rail() -> impl IntoView {
    let items = [
        ("toc-rail-overview", "Overview", 2, 5),
        ("toc-rail-installation", "Installation", 2, 4),
        ("toc-rail-package-manager", "Package Manager", 3, 4),
        ("toc-rail-peer", "Peer Dependencies", 3, 4),
        ("toc-rail-usage", "Usage", 2, 5),
        ("toc-rail-server", "Server Components", 3, 5),
        ("toc-rail-styling", "Styling", 3, 4),
        ("toc-rail-theming", "Theming", 4, 5),
        ("toc-rail-api", "API Reference", 2, 7),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, depth, _)| TocEntry { value, label, depth }).collect();
    view! {
        <Toc class="max-w-2xl" items=entries.clone()>
            <TocContent class="h-80 pe-2">
                {items
                    .map(|(value, label, depth, lines)| {
                        let bar = view! { <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div> };
                        match depth {
                            2 => view! { <section class="flex flex-col gap-3 not-first:mt-12"><h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>{bar}</section> }.into_any(),
                            3 => view! { <section class="mt-6 flex flex-col gap-3"><h3 id=value class="scroll-mt-4 font-semibold">{label}</h3>{bar}</section> }.into_any(),
                            _ => view! { <section class="mt-6 flex flex-col gap-3"><h4 id=value class="scroll-mt-4 text-sm font-semibold">{label}</h4>{bar}</section> }.into_any(),
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav>
                <TocTitle>"On this page"</TocTitle>
                <TocList class="pb-1 before:hidden">
                    {entries
                        .into_iter()
                        .map(|item| {
                            // The rail steps in 12px per level; the active segment turns primary.
                            let inset = (item.depth as i32 - 2) * 12;
                            view! {
                                <TocItem item=item class="ps-0 data-[depth=3]:ps-0 data-[depth=4]:ps-0 data-[depth=5]:ps-0">
                                    <TocLink class="group/rail rounded-none py-[0.35rem] pe-0 text-[0.8125rem] leading-[1.4] data-active:font-normal data-active:text-primary">
                                        <span
                                            aria-hidden="true"
                                            class="absolute inset-y-0 w-px bg-border group-data-active/rail:bg-primary"
                                            style=format!("inset-inline-start: {inset}px")
                                        ></span>
                                        <span class="block" style=format!("padding-inline-start: {}px", inset + 14)>{item.label}</span>
                                    </TocLink>
                                </TocItem>
                            }
                        })
                        .collect_view()}
                </TocList>
            </TocNav>
        </Toc>
    }
}
// </with_rail>

// <with_select>
fn with_select() -> impl IntoView {
    let items = [
        ("toc-select-introduction", "Introduction", 8),
        ("toc-select-getting-started", "Getting Started", 7),
        ("toc-select-installation", "Installation", 6),
        ("toc-select-usage", "Usage", 9),
        ("toc-select-conclusion", "Conclusion", 7),
    ];
    let entries: Vec<TocEntry> = items.iter().map(|&(value, label, _)| TocEntry { value, label, depth: 2 }).collect();
    fn picker() -> impl IntoView {
        let toc = use_toc();
        let value = Signal::derive(move || toc.active.with(|a| a.first().cloned().unwrap_or_default()));
        view! {
            <div class="flex flex-col gap-2">
                <TocTitle class="px-0">"On this page"</TocTitle>
                <Select class="w-full" label="On this page" value=value on_change=move |v: String| toc.scroll_to(&v, true)>
                    {toc.items.get_value().into_iter().map(|e| view! { <option value=e.value>{e.label}</option> }).collect_view()}
                </Select>
            </div>
        }
    }
    view! {
        <Toc class="h-80 max-w-2xl flex-col items-stretch gap-4" items=entries>
            <TocNav class="w-full">{picker()}</TocNav>
            <TocContent class="min-h-0 flex-1 pe-2">
                {items
                    .map(|(value, label, lines)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="rounded-md bg-muted" style=format!("height: {}rem", lines as f64 * 0.75)></div>
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
        </Toc>
    }
}
// </with_select>

// <with_tree_view>
fn with_tree_view() -> impl IntoView {
    let sections = [
        ("toc-tree-guides", "Guides", &[("toc-tree-quick-start", "Quick Start"), ("toc-tree-manual-setup", "Manual Setup")][..]),
        ("toc-tree-core-concepts", "Core Concepts", &[("toc-tree-props", "Props"), ("toc-tree-events", "Events"), ("toc-tree-context", "Context")][..]),
        ("toc-tree-advanced", "Advanced", &[("toc-tree-root-provider", "Root Provider"), ("toc-tree-custom-rendering", "Custom Rendering")][..]),
    ];
    let entries: Vec<TocEntry> = sections
        .iter()
        .flat_map(|&(value, label, subs)| {
            std::iter::once(TocEntry { value, label, depth: 2 }).chain(subs.iter().map(|&(value, label)| TocEntry { value, label, depth: 3 }))
        })
        .collect();
    let collection = RwSignal::new(
        sections
            .iter()
            .map(|(value, label, subs)| TreeNode::folder(value, label, subs.iter().map(|(v, l)| TreeNode::file(v, l)).collect()))
            .collect::<Vec<_>>(),
    );
    // Follows the active heading: opens its section and selects its row.
    fn tree(collection: RwSignal<Vec<TreeNode>>) -> impl IntoView {
        let toc = use_toc();
        let expanded = RwSignal::new(Vec::<String>::new());
        let selected = RwSignal::new(Vec::<String>::new());
        Effect::new(move |_| {
            let Some(id) = toc.active.with(|a| a.first().cloned()) else { return };
            let parent = collection.with_untracked(|c| {
                c.iter().find(|n| n.id == id || n.children.as_ref().is_some_and(|ch| ch.iter().any(|x| x.id == id))).map(|n| n.id.clone())
            });
            if let Some(parent) = parent {
                expanded.update(|e| {
                    if !e.contains(&parent) {
                        e.push(parent);
                    }
                });
            }
            if selected.with_untracked(|s| s.first() != Some(&id)) {
                selected.set(vec![id]);
            }
        });
        // A click on a row scrolls the article to it.
        Effect::new(move |_| {
            let Some(id) = selected.with(|s| s.first().cloned()) else { return };
            if toc.active.with_untracked(|a| !a.contains(&id)) {
                toc.scroll_to(&id, true);
            }
        });
        fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
            let name = n.name.clone();
            match n.children.clone() {
                Some(children) => view! {
                    <TreeViewNode node=n path=path.clone()>
                        <TreeViewBranch>
                            <TreeViewBranchItem>{name}</TreeViewBranchItem>
                            <TreeViewBranchContent>
                                {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                            </TreeViewBranchContent>
                        </TreeViewBranch>
                    </TreeViewNode>
                }
                .into_any(),
                None => view! {
                    <TreeViewNode node=n path=path>
                        <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                    </TreeViewNode>
                }
                .into_any(),
            }
        }
        view! {
            <TreeView collection=collection expanded=expanded selected=selected>
                <TreeViewLabel>"On this page"</TreeViewLabel>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        }
    }
    view! {
        <Toc class="max-w-2xl" items=entries>
            <TocContent class="h-80 pe-2">
                {sections
                    .map(|(value, label, subs)| {
                        view! {
                            <section class="flex flex-col gap-3 not-first:mt-12">
                                <h2 id=value class="scroll-mt-4 text-lg font-semibold">{label}</h2>
                                <div class="h-12 rounded-md bg-muted"></div>
                                {subs
                                    .iter()
                                    .map(|&(v, l)| {
                                        view! {
                                            <h3 id=v class="mt-4 scroll-mt-4 font-semibold">{l}</h3>
                                            <div class="h-24 rounded-md bg-muted"></div>
                                        }
                                    })
                                    .collect_view()}
                            </section>
                        }
                    })
                    .collect_view()}
            </TocContent>
            <TocNav class="w-56">{tree(collection)}</TocNav>
        </Toc>
    }
}
// </with_tree_view>
