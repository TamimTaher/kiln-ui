//! The RTL examples published in the shadcn component documentation.

use super::*;
use crate::examples::rtl_locale::RtlLanguage;
use crate::ui::select::Select;

const DATA_TABLE_ID: &str = "data-table-rtl-payments";

pub(super) fn is_catalog_path(path: &str) -> bool {
    let path = path.trim_start_matches('/');
    path == "rtl-components" || path.starts_with("rtl-components/")
}

// One Rust preview per component, shared across the three reference backends.
const COMPONENTS: &[&str] = &[
    "accordion", "alert", "alert-dialog", "aspect-ratio", "avatar", "badge", "breadcrumb",
    "button", "button-group", "calendar", "card", "carousel", "chart", "checkbox",
    "code-block", "collapsible", "combobox", "command", "context-menu", "data-table",
    "date-picker", "dialog", "direction", "drawer", "dropdown-menu", "empty", "field",
    "hover-card", "input", "input-group", "input-otp", "item", "kbd", "label", "menubar",
    "native-select", "navigation-menu", "pagination", "popover", "progress", "radio-group",
    "resizable", "scroll-area", "select", "separator", "sheet", "sidebar", "skeleton", "slider",
    "spinner", "switch", "table", "tabs", "textarea", "toggle", "toggle-group", "tooltip",
    "typography",
];

fn doc_slug(component: &str) -> &str {
    if component == "typography" { "prose" } else { component }
}

fn demo_id(component: &str) -> &'static str {
    if component == "data-table" { DATA_TABLE_ID } else { "rtl" }
}

pub(super) fn has_language_choice(doc: Doc, id: &str) -> bool {
    id == DATA_TABLE_ID || (id == "rtl" && component_for_doc(doc.slug).is_some())
        || (doc.slug == "direction" && id == "nested")
}

pub(super) fn component_for_doc(slug: &str) -> Option<&'static str> {
    COMPONENTS.iter().copied().find(|part| doc_slug(part) == slug)
}

pub(super) fn initial_language() -> RtlLanguage {
    use_location().query.with_untracked(|query| {
        RtlLanguage::from_code(query.get("lang").as_deref().unwrap_or("ar"))
    })
}

#[component]
pub(super) fn RtlLanguageSelect(language: RwSignal<RtlLanguage>) -> impl IntoView {
    let selected = Signal::derive(move || language.get().code().to_owned());
    view! {
        <Select label="RTL example language" value=selected on_change=move |code: String| {
            language.set(RtlLanguage::from_code(&code));
        }>
            <option value="ar" lang="ar">"العربية"</option>
            <option value="he" lang="he">"עברית"</option>
        </Select>
    }
}

#[component]
pub(super) fn RtlCatalog() -> impl IntoView {
    document().set_title(&format!("RTL Component Examples · {NAME}"));
    let params = use_params_map();
    let selection = Memo::new(move |_| params.with(|params| params.get("component")));
    let language = RwSignal::new(initial_language());
    let filter = RwSignal::new(String::new());
    let selects = move |component| selection.with(|value| value.as_deref().unwrap_or("accordion") == component);

    view! {
        <main class="min-w-0 flex-1 border-border px-4 py-9 sm:px-7 xl:px-10 lg:border-x">
            <header class="mb-7 border-b border-border pb-6">
                <p class="mb-2 text-sm text-muted-foreground"><A href="/examples" attr:class="hover:text-foreground">"Examples"</A></p>
                <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">"RTL Component Examples"</h1>
                <p class="mt-3 max-w-xl text-muted-foreground">{format!("Try {} Rust component previews in Arabic and Hebrew.", COMPONENTS.len())}</p>
            </header>
            <div class="grid min-w-0 gap-6 xl:grid-cols-[12rem_minmax(0,1fr)]">
                <nav aria-label="RTL components" class="min-w-0 xl:row-start-1">
                    <label for="rtl-component-filter" class="sr-only">"Find a component"</label>
                    <input id="rtl-component-filter" type="search" placeholder="Find a component"
                        class="h-9 w-full rounded-control border bg-background px-3 text-sm focus-visible:ring-2 focus-visible:ring-ring"
                        on:input=move |event| filter.set(event_target_value(&event)) />
                    <ul class="mt-2 flex max-h-44 flex-wrap content-start gap-1 overflow-y-auto overscroll-contain xl:max-h-[64vh] xl:flex-col xl:flex-nowrap">
                        {COMPONENTS.iter().filter_map(|&component| {
                            let doc = DOCS.iter().find(|doc| doc.slug == doc_slug(component))?;
                            let name = if component == "typography" { "Typography" } else { doc.title };
                            let search = format!("{component} {}", name.to_lowercase());
                            Some(view! {
                                <li data-rtl-component=component class:hidden=move || !filter.with(|query| search.contains(&query.trim().to_lowercase()))>
                                    <A href=move || format!("/rtl-components/{component}?lang={}", language.get().code())
                                        attr:aria-current=move || selects(component).then_some("page")
                                        attr:class="block rounded-control border border-transparent px-2.5 py-1.5 text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:text-foreground">
                                        {name}
                                    </A>
                                </li>
                            })
                        }).collect_view()}
                    </ul>
                </nav>
                {move || {
                    let selected = selection.get();
                    let slug = selected.as_deref().unwrap_or("accordion");
                    let Some(&component) = COMPONENTS.iter().find(|&&name| name == slug) else {
                        return view! { <p class="text-muted-foreground">"RTL example not found. Select a component from the list."</p> }.into_any();
                    };
                    let Some(&doc) = DOCS.iter().find(|doc| doc.slug == doc_slug(component)) else {
                        return ().into_any();
                    };
                    let title = if component == "typography" { "Typography" } else { doc.title };
                    let id = demo_id(component);
                    view! {
                        <section class="min-w-0">
                            <header class="mb-4 flex flex-wrap items-baseline justify-between gap-2">
                                <h2 class="text-xl font-semibold">{title}</h2>
                                <A href=move || format!("/{}?lang={}#{}", doc.slug, language.get().code(), id)
                                    attr:class="text-sm text-muted-foreground underline underline-offset-4 hover:text-foreground">
                                    {format!("{title} documentation")}
                                </A>
                            </header>
                            <Preview doc=doc id=id rtl_language=language />
                        </section>
                    }.into_any()
                }}
            </div>
        </main>
    }
}
