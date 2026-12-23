//! A JSON value as a tree people open level by level, from a starting
//! depth you set. Each closed branch shows a short preview of what's
//! inside, and Maps, Sets, Dates and undefined read as they do in a
//! browser's console.

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// A value to show.
#[derive(Clone, PartialEq, Debug)]
pub enum JsonValue {
    Null,
    Undefined,
    Bool(bool),
    Number(f64),
    Str(String),
    /// An instant, shown as its ISO string.
    Date(String),
    Array(Vec<JsonValue>),
    /// Keys and values, in order.
    Object(Vec<(String, JsonValue)>),
    Map(Vec<(JsonValue, JsonValue)>),
    Set(Vec<JsonValue>),
}

impl From<&str> for JsonValue {
    fn from(s: &str) -> Self {
        JsonValue::Str(s.to_string())
    }
}

impl From<f64> for JsonValue {
    fn from(n: f64) -> Self {
        JsonValue::Number(n)
    }
}

impl From<i32> for JsonValue {
    fn from(n: i32) -> Self {
        JsonValue::Number(n as f64)
    }
}

impl From<bool> for JsonValue {
    fn from(b: bool) -> Self {
        JsonValue::Bool(b)
    }
}

/// An object from key and value pairs.
pub fn obj<const N: usize>(pairs: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// An array.
pub fn arr(items: impl IntoIterator<Item = impl Into<JsonValue>>) -> JsonValue {
    JsonValue::Array(items.into_iter().map(Into::into).collect())
}

/// How many entries a closed branch's preview lists before "…".
const PREVIEW_ITEMS: usize = 3;

impl JsonValue {
    fn kind(&self) -> &'static str {
        match self {
            JsonValue::Null => "null",
            JsonValue::Undefined => "undefined",
            JsonValue::Bool(_) => "boolean",
            JsonValue::Number(_) => "number",
            JsonValue::Str(_) => "string",
            JsonValue::Date(_) => "date",
            JsonValue::Array(_) => "array",
            JsonValue::Object(_) => "object",
            JsonValue::Map(_) => "map",
            JsonValue::Set(_) => "set",
        }
    }

    fn children(&self) -> Option<Vec<(String, JsonValue)>> {
        match self {
            JsonValue::Object(pairs) => Some(pairs.clone()),
            JsonValue::Array(items) => {
                let mut out: Vec<(String, JsonValue)> = items.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect();
                out.push(("length".into(), JsonValue::Number(items.len() as f64)));
                Some(out)
            }
            JsonValue::Map(entries) => Some(entries.iter().map(|(k, v)| (k.short(), v.clone())).collect()),
            JsonValue::Set(items) => Some(items.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect()),
            _ => None,
        }
    }

    /// The value on one line, nested containers as a word.
    fn short(&self) -> String {
        match self {
            JsonValue::Null => "null".into(),
            JsonValue::Undefined => "undefined".into(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Number(n) => n.to_string(),
            JsonValue::Str(s) => format!("\"{s}\""),
            JsonValue::Date(d) => d.clone(),
            JsonValue::Array(items) => format!("Array({})", items.len()),
            JsonValue::Object(_) => "Object".into(),
            JsonValue::Map(e) => format!("Map({})", e.len()),
            JsonValue::Set(e) => format!("Set({})", e.len()),
        }
    }

    /// A closed branch's preview: its first few entries.
    fn preview(&self) -> (String, String, String) {
        fn list(parts: Vec<String>, total: usize) -> String {
            let more = if total > PREVIEW_ITEMS { ", …" } else { "" };
            format!(" {}{more} ", parts.into_iter().take(PREVIEW_ITEMS).collect::<Vec<_>>().join(", "))
        }
        match self {
            JsonValue::Object(p) => ("{".into(), list(p.iter().map(|(k, v)| format!("{k}: {}", v.short())).collect(), p.len()), "}".into()),
            JsonValue::Array(a) => (format!("({}) [", a.len()), list(a.iter().map(JsonValue::short).collect(), a.len()), "]".into()),
            JsonValue::Map(e) => (format!("Map({}) {{", e.len()), list(e.iter().map(|(k, v)| format!("{} => {}", k.short(), v.short())).collect(), e.len()), "}".into()),
            JsonValue::Set(e) => (format!("Set({}) {{", e.len()), list(e.iter().map(JsonValue::short).collect(), e.len()), "}".into()),
            other => (String::new(), other.short(), String::new()),
        }
    }

    fn noun(&self) -> &'static str {
        match self {
            JsonValue::Array(_) => "Array",
            JsonValue::Map(_) => "Map",
            JsonValue::Set(_) => "Set",
            _ => "Object",
        }
    }
}

/// The JSON tree. Branches at `default_expanded_depth` or above start open.
#[component]
pub fn JsonTreeView(
    #[prop(into)] data: JsonValue,
    /// How many levels start open: 0 for all closed.
    #[prop(optional)]
    default_expanded_depth: usize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Arrows move between the rows on screen; Right opens a branch or
    // moves into it, Left closes one or moves to its parent.
    let keys = move |ev: ev::KeyboardEvent| {
        let Some(root) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let Ok(list) = root.query_selector_all("[data-part=branch-control], [data-part=item]") else { return };
        let rows: Vec<web_sys::HtmlElement> = (0..list.length())
            .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
            .filter(|r| r.offset_parent().is_some())
            .collect();
        let focused = document().active_element();
        let Some(at) = rows.iter().position(|r| focused.as_ref() == Some(r.unchecked_ref())) else { return };
        let row = &rows[at];
        let is_branch = row.get_attribute("data-part").as_deref() == Some("branch-control");
        let open = row.get_attribute("data-state").as_deref() == Some("open");
        let target = match ev.key().as_str() {
            "ArrowDown" => rows.get(at + 1).cloned(),
            "ArrowUp" => at.checked_sub(1).and_then(|i| rows.get(i).cloned()),
            "Home" => rows.first().cloned(),
            "End" => rows.last().cloned(),
            "ArrowRight" if is_branch && !open => {
                row.click();
                None
            }
            "ArrowRight" if is_branch => rows.get(at + 1).cloned(),
            "ArrowLeft" if is_branch && open => {
                row.click();
                None
            }
            "ArrowLeft" => row
                .parent_element()
                .and_then(|e| e.closest("[data-part=branch-content]").ok().flatten())
                .and_then(|c| c.previous_element_sibling())
                .and_then(|c| c.dyn_into::<web_sys::HtmlElement>().ok()),
            _ => return,
        };
        ev.prevent_default();
        if let Some(t) = target {
            for r in &rows {
                r.set_tab_index(-1);
            }
            t.set_tab_index(0);
            let _ = t.focus();
        }
    };
    view! {
        <div
            class=super::class::merge(
                "w-full min-w-0 font-mono text-foreground [&_[data-kind=key]]:min-w-0 [&_[data-kind=key]]:max-w-[40%] [&_[data-kind=key]]:shrink [&_[data-kind=key]]:truncate [&_[data-kind=colon]]:shrink-0 [&_[data-kind=preview]]:min-w-0 [&_[data-kind=preview]]:flex-1 [&_[data-kind=preview]]:truncate",
                &class,
            )
            data-slot="json-tree-view"
            on:keydown=keys
        >
            <div
                aria-label="Tree View"
                class="flex w-full min-w-0 flex-col text-xs leading-7 text-muted-foreground **:gap-1 [&_svg]:size-4 **:data-[kind=colon]:mx-1 **:data-[kind=colon]:text-muted-foreground **:data-[kind=key]:font-medium **:data-[kind=key]:text-foreground **:data-[type=boolean]:font-semibold **:data-[type=boolean]:text-warning **:data-[type=null]:font-semibold **:data-[type=null]:italic **:data-[type=null]:text-muted-foreground **:data-[type=number]:text-info **:data-[type=string]:text-success"
                data-slot="json-tree-view-tree"
                role="tree"
            >
                {node(None, data, 1, default_expanded_depth, true)}
            </div>
        </div>
    }
}

/// One value: a branch that opens, or an item.
fn node(key: Option<String>, value: JsonValue, depth: usize, open_to: usize, first: bool) -> AnyView {
    let kind = value.kind();
    let Some(children) = value.children() else {
        let label = match &key {
            Some(k) => format!("{k}: {}", value.short()),
            None => value.short(),
        };
        return view! {
            <div
                aria-label=label
                attr:aria-level=depth
                class="relative flex min-w-0 max-w-full overflow-hidden rounded-[8px] ps-[calc(((var(--depth)-1)*0.75rem)+0.75rem)] hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring/50"
                data-depth=depth
                data-part="item"
                role="treeitem"
                style=format!("--depth:{depth}")
                tabindex=if first { 0 } else { -1 }
            >
                <span class="flex min-w-0 max-w-full flex-1 items-baseline overflow-hidden" data-part="item-text">
                    {key.map(|k| view! { <span data-kind="key">{k}</span><span data-kind="colon">": "</span> })}
                    <span data-kind="preview" data-type=kind>{value.short()}</span>
                </span>
            </div>
        }
        .into_any();
    };
    let open = RwSignal::new(depth <= open_to);
    let state = move || if open.get() { "open" } else { "closed" };
    let (before, inside, after) = value.preview();
    let label = format!(
        "{}{}, expandable with {} {}",
        key.as_ref().map(|k| format!("{k}: ")).unwrap_or_default(),
        value.noun(),
        children.len() - usize::from(matches!(value, JsonValue::Array(_))),
        if matches!(value, JsonValue::Object(_)) { "properties" } else { "items" }
    );
    let children = StoredValue::new(children);
    view! {
        <div aria-expanded=move || open.get().to_string() attr:aria-level=depth data-depth=depth data-part="branch" data-state=state role="treeitem" style=format!("--depth:{depth}")>
            <div
                aria-label=label
                class="flex min-w-0 max-w-full select-none overflow-hidden rounded-[8px] px-2 ps-[calc((var(--depth)-1)*0.75rem)] hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring/50"
                data-depth=depth
                data-part="branch-control"
                data-state=state
                on:click=move |_| open.update(|o| *o = !*o)
                on:keydown=move |ev: ev::KeyboardEvent| {
                    if matches!(ev.key().as_str(), "Enter" | " ") {
                        ev.prevent_default();
                        open.update(|o| *o = !*o);
                    }
                }
                role="button"
                tabindex=if first { 0 } else { -1 }
            >
                <div
                    aria-hidden="true"
                    class="me-1 inline-flex shrink-0 origin-center items-center justify-center data-[state=open]:rotate-90"
                    data-part="branch-indicator"
                    data-state=state
                >
                    <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" viewBox="0 0 24 24">
                        <path d="m9 18 6-6-6-6" />
                    </svg>
                </div>
                <span class="flex min-w-0 max-w-full flex-1 items-baseline overflow-hidden" data-part="branch-text" data-state=state>
                    {key.map(|k| view! { <span data-kind="key">{k}</span><span data-kind="colon">": "</span> })}
                    <span data-kind="preview" data-root=(depth == 1).then_some("") data-type=kind>
                        <span data-kind="brace">{before}</span>
                        <span data-kind="preview-text">{inside}</span>
                        <span data-kind="brace">{after}</span>
                    </span>
                </span>
            </div>
            // Mounted only while open, as the reference's lazy branches.
            <Show when=move || open.get()>
                <div class="relative" data-depth=depth data-part="branch-content" role="group">
                    {children.get_value().into_iter().map(|(k, v)| node(Some(k), v, depth + 1, open_to, false)).collect_view()}
                </div>
            </Show>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_read_like_a_console() {
        let tags = arr(["user", "premium", "verified"]);
        assert_eq!(tags.preview(), ("(3) [".into(), " \"user\", \"premium\", \"verified\" ".into(), "]".into()));
        let scores = arr([95, 87, 92, 78, 100]);
        assert_eq!(scores.preview().1, " 95, 87, 92, … ");
        let o = obj([("lat", 37.7749.into()), ("lng", (-122.4194).into())]);
        assert_eq!(o.preview().1, " lat: 37.7749, lng: -122.4194 ");
    }
}
