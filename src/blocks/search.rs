//! Search blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, FILE_TEXT, FOLDER, SEARCH, USER};
use crate::ui::kbd::Kbd;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "search",
    title: "Search",
    summary: "One box that looks everywhere at once.",
    examples: &[
        ("search-global", "Global Search Panel", "Global search", "A search panel over people, projects and docs. Results narrow as you type, grouped by kind, with a count for each."),
    ],
    source: include_str!("search.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "search-global" => search_global().into_any(),
        _ => ().into_any(),
    }
}

// <search-global>
fn search_global() -> impl IntoView {
    // What can be found: its kind, its name and a line about it.
    let items = [
        ("People", "Amara Okafor", "Chief Executive"),
        ("People", "Jonas Keller", "Staff Engineer"),
        ("People", "Rina Sato", "Head of Design"),
        ("Projects", "api", "Deployed 2 minutes ago"),
        ("Projects", "web", "Rolled back yesterday"),
        ("Projects", "billing-worker", "Paused"),
        ("Docs", "Getting started", "Install the CLI and ship a release"),
        ("Docs", "Rollbacks", "Take a release back in one step"),
        ("Docs", "API keys", "Make and revoke keys"),
    ];
    let query = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="overflow-hidden rounded-xl border border-border bg-card shadow-lg">
                    <div class="flex items-center gap-3 border-b border-border px-4">
                        <span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=SEARCH /></span>
                        <input type="search" aria-label="Search everything" placeholder="Search people, projects and docs" class="h-12 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground" prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev)) />
                        <Kbd>"Esc"</Kbd>
                    </div>
                    <div class="max-h-96 overflow-y-auto p-2">
                        {move || {
                            let needle = query.get().trim().to_lowercase();
                            let groups: Vec<_> = ["People", "Projects", "Docs"]
                                .into_iter()
                                .map(|kind| (kind, items.into_iter().filter(|item| item.0 == kind && (needle.is_empty() || item.1.to_lowercase().contains(&needle))).collect::<Vec<_>>()))
                                .filter(|group| !group.1.is_empty())
                                .collect();
                            if groups.is_empty() {
                                return view! { <p class="px-3 py-8 text-center text-sm text-muted-foreground">{format!("Nothing matches “{}”.", query.get().trim())}</p> }.into_any();
                            }
                            groups
                                .into_iter()
                                .map(|(kind, found)| view! {
                                    <p class="flex items-center justify-between px-3 pb-1 pt-3 text-xs font-medium text-muted-foreground"><span>{kind}</span><span class="tabular-nums">{found.len()}</span></p>
                                    <ul>
                                        {found
                                            .into_iter()
                                            .map(|(kind, name, about)| view! {
                                                <li><button type="button" class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-left hover:bg-muted">
                                                    <span class="flex size-8 shrink-0 items-center justify-center rounded-md bg-muted text-muted-foreground [&_svg]:size-4"><Icon d={match kind { "People" => USER, "Projects" => FOLDER, _ => FILE_TEXT }} /></span>
                                                    <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">{name}</span><span class="block truncate text-muted-foreground">{about}</span></span>
                                                </button></li>
                                            })
                                            .collect_view()}
                                    </ul>
                                })
                                .collect_view()
                                .into_any()
                        }}
                    </div>
                    <p class="flex items-center gap-3 border-t border-border px-4 py-2 text-xs text-muted-foreground"><span><Kbd>"↑"</Kbd><Kbd>"↓"</Kbd>" to move"</span><span><Kbd>"↵"</Kbd>" to open"</span></p>
                </div>
            </div>
        </section>
    }
}
// </search-global>
