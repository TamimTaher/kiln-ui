//! An API reference: one row per prop, its name and type always in view.
//! A row with more to say is a button that opens its description, default,
//! parameters and return type, so a long API stays short until the reader
//! needs one detail.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum TypeTableSize {
    #[default]
    Default,
    /// Less padding on the header and every row.
    Compact,
}

#[derive(Clone, Copy)]
struct Ctx {
    open: RwSignal<Vec<String>>,
    multiple: bool,
    collapsible: bool,
    disabled: bool,
    on_change: Option<Callback<Vec<String>>>,
    id: usize,
}

impl Ctx {
    fn toggle(self, value: &str) {
        let mut next = self.open.get_untracked();
        if let Some(at) = next.iter().position(|v| v == value) {
            if !self.collapsible && next.len() == 1 {
                return;
            }
            next.remove(at);
        } else if self.multiple {
            next.push(value.to_string());
        } else {
            next = vec![value.to_string()];
        }
        self.open.set(next.clone());
        if let Some(cb) = self.on_change {
            cb.run(next);
        }
    }
}

/// A type that's long, a union, generic or a function gets its own line in
/// the open row, since the column truncates it.
fn needs_detail(ty: &str) -> bool {
    ty.chars().count() > 32 || ty.contains(['|', '&', '<', '>']) || ty.contains("=>")
}

const ROW: &str = "flex min-w-0 flex-1 items-center";
const TYPE_COLUMN: &str = "min-w-0 truncate font-mono text-muted-foreground @max-[20rem]:hidden";

/// The table. Rows open independently unless `multiple` is false.
#[component]
pub fn TypeTable(
    /// The open rows' values, when you hold them.
    #[prop(optional)]
    value: Option<RwSignal<Vec<String>>>,
    /// The rows open at first, when the table holds them.
    #[prop(optional, into)]
    default_value: Vec<String>,
    /// Called with the open rows after each change.
    #[prop(optional, into)]
    on_value_change: Option<Callback<Vec<String>>>,
    /// More than one row open at once.
    #[prop(default = true)]
    multiple: bool,
    /// The open row can be closed again.
    #[prop(default = true)]
    collapsible: bool,
    /// Every row disabled.
    #[prop(optional)]
    disabled: bool,
    #[prop(optional)] size: TypeTableSize,
    /// The first column's header.
    #[prop(default = "Prop".to_string(), into)]
    name_column: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    provide_context(Ctx { open: value.unwrap_or_else(|| RwSignal::new(default_value)), multiple, collapsible, disabled, on_change: on_value_change, id });
    // Arrows, Home and End move between the rows that open, wrapping around.
    let roam = move |ev: ev::KeyboardEvent| {
        let key = ev.key();
        if !matches!(key.as_str(), "ArrowDown" | "ArrowUp" | "Home" | "End") {
            return;
        }
        let Some(root) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let Ok(list) = root.query_selector_all("[data-slot=type-table-trigger]:not(:disabled)") else { return };
        let rows: Vec<web_sys::HtmlElement> = (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect();
        let focused = document().active_element();
        let Some(at) = rows.iter().position(|r| focused.as_ref() == Some(r.unchecked_ref())) else { return };
        let next = match key.as_str() {
            "ArrowDown" => (at + 1) % rows.len(),
            "ArrowUp" => (at + rows.len() - 1) % rows.len(),
            "Home" => 0,
            _ => rows.len() - 1,
        };
        ev.prevent_default();
        let _ = rows[next].focus();
    };
    view! {
        <div class=merge("w-full", &class) data-slot="type-table">
            <div
                class="group/type-table not-typeset @container flex w-full flex-col overflow-hidden rounded-[14px] border bg-card p-1 text-sm text-foreground"
                data-size=if size == TypeTableSize::Compact { "compact" } else { "default" }
                on:keydown=roam
            >
                <div
                    class="flex w-full min-w-0 items-center justify-between gap-3 px-3 py-1 text-xs font-medium text-muted-foreground group-data-[size=compact]/type-table:py-0.5"
                    data-slot="type-table-header"
                >
                    <span class=ROW>
                        <span class="w-1/4 min-w-fit pe-2">{name_column}</span>
                        <span class="min-w-0 @max-[20rem]:hidden">"Type"</span>
                    </span>
                    <span aria-hidden="true" class="size-4 shrink-0"></span>
                </div>
                {children()}
            </div>
        </div>
    }
}

/// A value in a chip; a long one takes the whole line.
fn code_value(text: String) -> impl IntoView {
    let block = text.chars().count() > 40;
    view! {
        <code class=if block {
            "block w-full min-w-0 whitespace-normal break-words rounded-[8px] border border-border bg-muted px-2 py-1.5 font-mono text-foreground"
        } else {
            "inline-block max-w-full min-w-0 whitespace-normal break-words rounded-[8px] border border-border bg-muted px-1.5 py-0.5 font-mono text-foreground"
        }>{text}</code>
    }
}

/// One prop. It opens when it has a description, a default, parameters,
/// a return type or a type too long for its column.
#[component]
pub fn TypeTableItem(
    /// The first column, and the row's value unless `value` is set.
    #[prop(into)]
    name: String,
    /// The second column.
    #[prop(into)]
    ty: String,
    /// A question mark after the name.
    #[prop(optional)]
    optional: bool,
    /// Shown as Default when open.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// Strikes the name, and says deprecated to screen readers.
    #[prop(optional)]
    deprecated: bool,
    /// Faded, and can't be focused or opened.
    #[prop(optional)]
    disabled: bool,
    /// For a function: each parameter's name and description.
    #[prop(optional)]
    parameters: Vec<(&'static str, &'static str)>,
    /// The return type, shown when open.
    #[prop(optional, into)]
    returns: Option<String>,
    /// The full signature when open, instead of the column's.
    #[prop(optional, into)]
    type_description: Option<String>,
    /// A link for the type.
    #[prop(optional, into)]
    type_description_link: Option<String>,
    /// The row's value; `name` when unset.
    #[prop(optional, into)]
    value: Option<String>,
    #[prop(optional, into)] class: String,
    /// The description, rendered when the row opens.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let c = expect_context::<Ctx>();
    let type_detail = type_description.filter(|t| !t.trim().is_empty()).or_else(|| needs_detail(&ty).then(|| ty.clone()));
    let has_panel = children.is_some() || default_value.is_some() || !parameters.is_empty() || returns.is_some() || type_detail.is_some();
    let name_view = {
        let name = name.clone();
        view! {
            <code
                class=if deprecated {
                    "w-1/4 min-w-fit break-words pe-2 text-start font-mono font-medium text-primary/50 line-through"
                } else {
                    "w-1/4 min-w-fit break-words pe-2 text-start font-mono font-medium text-primary"
                }
                data-slot="type-table-name"
            >
                {name}
                {optional.then_some("?")}
                {deprecated.then(|| view! { <span class="sr-only">" (deprecated)"</span> })}
            </code>
        }
    };
    if !has_panel {
        let column = match type_description_link {
            Some(href) => view! { <a class=format!("{TYPE_COLUMN} text-inherit no-underline hover:text-foreground") data-slot="type-table-type" href=href title=ty.clone()>{ty.clone()}</a> }.into_any(),
            None => view! { <span class=TYPE_COLUMN data-slot="type-table-type" title=ty.clone()>{ty.clone()}</span> }.into_any(),
        };
        return view! {
            <div
                class=merge(
                    "flex min-h-9 scroll-mt-20 items-center justify-between gap-3 overflow-hidden rounded-[10px] px-3 py-2 group-data-[size=compact]/type-table:min-h-7 group-data-[size=compact]/type-table:py-1",
                    &class,
                )
                data-slot="type-table-item"
            >
                <span class=ROW>{name_view}{column}</span>
                <span aria-hidden="true" class="size-4 shrink-0"></span>
            </div>
        }
        .into_any();
    }

    let value = StoredValue::new(value.unwrap_or_else(|| name.clone()));
    let open = Memo::new(move |_| c.open.with(|o| value.with_value(|v| o.contains(v))));
    let disabled = disabled || c.disabled;
    let slug: String = value.get_value().chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' }).collect();
    let (trigger_id, panel_id) = (format!("type-table-{}-{slug}-trigger", c.id), format!("type-table-{}-{slug}-panel", c.id));
    let (own_id, controls) = (trigger_id.clone(), panel_id.clone());
    // A linked type gets its line even when the column shows it whole.
    let type_detail = if type_description_link.is_some() { type_detail.or_else(|| Some(ty.clone())) } else { type_detail };
    // The open panel's lines: the description, then Type, Default,
    // Parameters and Returns, each labeled.
    let detail = StoredValue::new((type_detail, type_description_link, default_value, parameters, returns));
    let children = StoredValue::new(children);
    let meta = |label: &'static str, body: AnyView| {
        view! {
            <p class="text-muted-foreground">{label}</p>
            <div class="min-w-0">{body}</div>
        }
    };
    let panel = move || {
        let (type_detail, link, default_value, parameters, returns) = detail.get_value();
        view! {
            <div
                aria-labelledby=trigger_id.clone()
                class="overflow-hidden rounded-none border-t text-sm"
                data-slot="type-table-content"
                id=panel_id.clone()
                role="region"
            >
                // Important, so a page-wide paragraph reset can't undo it.
                <div class="pb-2.5 pt-0 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4!">
                    <div class="grid grid-cols-[1fr_3fr] items-start gap-x-3 gap-y-4 p-3 text-sm">
                        {children.with_value(|c| c.as_ref().map(|c| view! { <div class="col-span-full text-pretty">{c()}</div> }))}
                        {type_detail.map(|shown| {
                            meta(
                                "Type",
                                match link.clone() {
                                    Some(href) => view! { <code class="inline-block max-w-full min-w-0 whitespace-normal break-words rounded-[8px] border border-border bg-muted px-1.5 py-0.5 font-mono text-foreground"><a data-slot="type-table-type-link" href=href>{shown}</a></code> }.into_any(),
                                    None => code_value(shown).into_any(),
                                },
                            )
                        })}
                        {default_value.map(|d| meta("Default", code_value(d).into_any()))}
                        {(!parameters.is_empty()).then(|| {
                            meta(
                                "Parameters",
                                view! {
                                    <div class="flex flex-col gap-2">
                                        {parameters
                                            .iter()
                                            .map(|(name, description)| view! {
                                                <div class="flex flex-wrap items-center gap-1">
                                                    <span class="text-nowrap font-mono font-medium">{*name}</span>
                                                    {(!description.trim().is_empty()).then(|| view! { <span aria-hidden="true">"–"</span><span>{*description}</span> })}
                                                </div>
                                            })
                                            .collect_view()}
                                    </div>
                                }
                                .into_any(),
                            )
                        })}
                        {returns.map(|r| meta("Returns", code_value(r).into_any()))}
                    </div>
                </div>
            </div>
        }
    };
    let type_span = view! { <span class=TYPE_COLUMN data-slot="type-table-type" title=ty.clone()>{ty.clone()}</span> };
    view! {
        <div
            class=merge(
                "scroll-mt-20 overflow-hidden rounded-[10px] border border-transparent transition-none not-last:border-b last:border-b data-[state=open]:border-border data-[state=open]:bg-background data-[state=open]:shadow-sm data-[state=open]:not-last:mb-2",
                &class,
            )
            data-disabled=disabled.then_some("")
            data-slot="type-table-item"
            data-state=move || if open.get() { "open" } else { "closed" }
        >
            <button
                type="button"
                aria-controls=move || open.get().then(|| controls.clone())
                aria-expanded=move || open.get().to_string()
                class="group/accordion-trigger relative flex min-h-12 w-full flex-1 items-start justify-between rounded-[10px] border border-transparent px-3 py-3 text-start text-sm font-normal outline-none transition-none hover:bg-muted focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 group-data-[size=compact]/type-table:min-h-9 group-data-[size=compact]/type-table:py-1.5"
                data-slot="type-table-trigger"
                data-state=move || if open.get() { "open" } else { "closed" }
                disabled=disabled
                id=own_id
                on:click=move |_| value.with_value(|v| c.toggle(v))
            >
                <span class=ROW>{name_view}{type_span}</span>
                <svg
                    aria-hidden="true"
                    class="pointer-events-none ms-auto size-4 shrink-0 text-muted-foreground"
                    fill="none"
                    stroke="currentColor"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    viewBox="0 0 24 24"
                >
                    <path d=move || if open.get() { crate::icons::CHEVRON_UP } else { crate::icons::CHEVRON_DOWN } />
                </svg>
            </button>
            // Mounted while open, as the reference's lazy, unmounting panel.
            <Show when=move || open.get()>{panel.clone()}</Show>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::needs_detail;

    #[test]
    fn long_or_compound_types_get_a_line() {
        assert!(needs_detail("(details: { value: string[] }) => void"));
        assert!(needs_detail("\"default\" | \"compact\""));
        assert!(!needs_detail("string[]"));
    }
}
