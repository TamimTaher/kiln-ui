use super::class::merge;
use super::icon::Icon;
use leptos::either::Either;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const CHECK: &str = "M20 6 9 17l-5-5";

/// How clicks and keys change the selection.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SelectionMode {
    /// One item; picking another replaces it.
    #[default]
    Single,
    /// Every click toggles its item.
    Multiple,
    /// A click replaces the selection, Ctrl or Cmd with a click toggles one
    /// item, Shift with a click selects a run. Like a file manager.
    Extended,
    /// Nothing stays selected; rows only report `on_select`.
    None,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ListboxItemVariant {
    #[default]
    Default,
    Destructive,
}

#[derive(Clone, Copy)]
struct ListCtx {
    selected: Signal<Vec<String>>,
    set: Callback<Vec<String>>,
    highlighted: RwSignal<Option<String>>,
    anchor: StoredValue<Option<String>>,
    typed: StoredValue<(String, f64)>,
    mode: SelectionMode,
    disabled: Signal<bool>,
    horizontal: bool,
    columns: Option<usize>,
    deselectable: bool,
    on_select: Option<Callback<String>>,
    id: StoredValue<String>,
    has_label: RwSignal<bool>,
    content: NodeRef<leptos::html::Div>,
}

/// One option as the keyboard sees it: (value, disabled, text).
type Opt = (String, bool, String);

impl ListCtx {
    fn option_id(self, value: &str) -> String {
        let safe: String = value.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        format!("{}-{safe}", self.id.get_value())
    }

    /// Every option in the list, in the order they are drawn.
    fn options(self) -> Vec<Opt> {
        let Some(content) = self.content.get_untracked() else { return Vec::new() };
        let Ok(list) = content.query_selector_all("[role=option]") else { return Vec::new() };
        (0..list.length())
            .filter_map(|i| list.item(i)?.dyn_into::<web_sys::Element>().ok())
            .map(|el| {
                let value = el.get_attribute("data-value").unwrap_or_default();
                let disabled = el.get_attribute("aria-disabled").as_deref() == Some("true");
                let text = el.text_content().unwrap_or_default().trim().to_lowercase();
                (value, disabled, text)
            })
            .collect()
    }

    /// Applies a press on `value`: `range` extends from the anchor (Shift),
    /// `add` toggles one item in extended mode (Ctrl or Cmd).
    fn pick(self, value: String, range: bool, add: bool) {
        if self.disabled.get_untracked() {
            return;
        }
        let now = self.selected.get_untracked();
        let run = || {
            let options = self.options();
            let anchor = self.anchor.get_value().unwrap_or_else(|| value.clone());
            let at = |v: &str| options.iter().position(|o| o.0 == v);
            match (at(&anchor), at(&value)) {
                (Some(a), Some(b)) => {
                    let (from, to) = (a.min(b), a.max(b));
                    options[from..=to].iter().filter(|o| !o.1).map(|o| o.0.clone()).collect()
                }
                _ => vec![value.clone()],
            }
        };
        let toggled = || {
            let mut next = now.clone();
            match next.iter().position(|v| *v == value) {
                Some(at) => {
                    next.remove(at);
                }
                None => next.push(value.clone()),
            }
            next
        };
        let next = match self.mode {
            SelectionMode::None => now.clone(),
            SelectionMode::Single if self.deselectable && now == [value.clone()] => Vec::new(),
            SelectionMode::Single => vec![value.clone()],
            SelectionMode::Multiple if range => {
                let mut next = now.clone();
                next.extend(run().into_iter().filter(|v| !now.contains(v)));
                next
            }
            SelectionMode::Multiple => toggled(),
            SelectionMode::Extended if range => run(),
            SelectionMode::Extended if add => toggled(),
            SelectionMode::Extended => vec![value.clone()],
        };
        if !range {
            self.anchor.set_value(Some(value.clone()));
        }
        self.highlighted.set(Some(value.clone()));
        if next != now {
            self.set.run(next);
        }
        if let Some(on_select) = self.on_select {
            on_select.run(value);
        }
    }
}

/// A list that keeps every option on screen, picked one at a time, several
/// at once or as a Shift-click range. Holds the selection; the rows go in a
/// `ListboxContent`.
#[component]
pub fn Listbox(
    /// The values selected at the start.
    #[prop(optional)]
    default_value: &'static [&'static str],
    /// The selected values, when you keep them.
    #[prop(optional, into)]
    value: Option<Signal<Vec<String>>>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<String>>>,
    /// Runs with an item's value whenever it is pressed, even if the
    /// selection doesn't change, such as to close a popover.
    #[prop(optional, into)]
    on_select: Option<Callback<String>>,
    #[prop(optional)] selection_mode: SelectionMode,
    /// Escape, or a press on the selected item, clears a single selection.
    #[prop(optional)]
    deselectable: bool,
    /// Left and Right move along a row.
    #[prop(optional)]
    horizontal: bool,
    /// Lays the items out as a grid this many columns wide, for the arrow
    /// keys; style `ListboxContent` as a grid to match.
    #[prop(optional)]
    columns: Option<usize>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let own = RwSignal::new(default_value.iter().map(|v| v.to_string()).collect::<Vec<_>>());
    let selected = value.unwrap_or_else(|| own.into());
    let set = Callback::new(move |next: Vec<String>| {
        if value.is_none() {
            own.set(next.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    // Its own owner, so a second list beside this one can't replace the
    // context that rows drawn later (in a `For`, say) look up.
    let owner = Owner::new();
    owner.with(|| provide_context(ListCtx {
        selected,
        set,
        highlighted: RwSignal::new(None),
        anchor: StoredValue::new(None),
        typed: StoredValue::new((String::new(), 0.0)),
        mode: selection_mode,
        disabled,
        horizontal,
        columns,
        deselectable,
        on_select,
        id: StoredValue::new(format!("listbox-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        has_label: RwSignal::new(false),
        content: NodeRef::new(),
    }));
    let view = owner.with(|| {
        view! {
            <div
                data-slot="listbox"
                data-disabled=move || disabled.get().then_some("")
                data-orientation=if horizontal { "horizontal" } else { "vertical" }
                class=merge("flex w-full flex-col gap-1.5 text-foreground", &class)
            >
                {children()}
            </div>
        }
    });
    // Built and mounted inside the owner too, where rows drawn later look.
    leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
}

/// A visible name for the list, above it.
#[component]
pub fn ListboxLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let list = expect_context::<ListCtx>();
    list.has_label.set(true);
    view! {
        <span id=format!("{}-label", list.id.get_value()) data-slot="listbox-label" class=format!("text-sm font-medium {class}")>
            {children()}
        </span>
    }
}

/// The list itself, one tab stop. The arrow keys move a highlight through
/// the items and Enter or Space selects it.
#[component]
pub fn ListboxContent(
    /// Names the list when there is no `ListboxLabel`.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let list = expect_context::<ListCtx>();
    let unnamed = label.is_none();
    let labelled_by = move || (unnamed && list.has_label.get()).then(|| format!("{}-label", list.id.get_value()));
    let active = move || list.highlighted.get().map(|value| list.option_id(&value));
    let focus = move |_| {
        if list.highlighted.get_untracked().is_some() {
            return;
        }
        let options = list.options();
        let selected = list.selected.get_untracked();
        let first = options
            .iter()
            .find(|o| !o.1 && selected.contains(&o.0))
            .or_else(|| options.iter().find(|o| !o.1))
            .map(|o| o.0.clone());
        list.highlighted.set(first);
    };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if list.disabled.get_untracked() {
            return;
        }
        let options = list.options();
        if options.is_empty() {
            return;
        }
        let here = list.highlighted.get_untracked().and_then(|value| options.iter().position(|o| o.0 == value));
        let last = options.len() - 1;
        // The next enabled option `by` steps away, staying put at the ends.
        let step = |by: isize| {
            let mut at = here.map_or(if by > 0 { -by } else { options.len() as isize }, |at| at as isize);
            loop {
                at += by;
                if at < 0 || at > last as isize {
                    return here;
                }
                if !options[at as usize].1 {
                    return Some(at as usize);
                }
            }
        };
        let many = matches!(list.mode, SelectionMode::Multiple | SelectionMode::Extended);
        let (next, prev) = if list.horizontal { ("ArrowRight", "ArrowLeft") } else { ("ArrowDown", "ArrowUp") };
        let key = ev.key();
        let typing = !list.typed.get_value().0.is_empty() && web_sys::js_sys::Date::now() - list.typed.get_value().1 < 500.0;
        let to = match (key.as_str(), list.columns) {
            ("ArrowDown", Some(columns)) => step(columns as isize),
            ("ArrowUp", Some(columns)) => step(-(columns as isize)),
            ("ArrowRight", Some(_)) => step(1),
            ("ArrowLeft", Some(_)) => step(-1),
            (k, _) if k == next => step(1),
            (k, _) if k == prev => step(-1),
            ("Home", _) => options.iter().position(|o| !o.1),
            ("End", _) => options.iter().rposition(|o| !o.1),
            ("Enter", _) | (" ", _) if !(key == " " && typing) => {
                ev.prevent_default();
                if let Some(at) = here {
                    list.pick(options[at].0.clone(), false, list.mode == SelectionMode::Extended && (ev.ctrl_key() || ev.meta_key()));
                }
                return;
            }
            ("a", _) | ("A", _) if many && (ev.ctrl_key() || ev.meta_key()) => {
                ev.prevent_default();
                list.set.run(options.iter().filter(|o| !o.1).map(|o| o.0.clone()).collect());
                return;
            }
            ("Escape", _) if list.deselectable => {
                list.set.run(Vec::new());
                return;
            }
            (k, _) if k.chars().count() == 1 && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key() => {
                // Typeahead: jump to the next item starting with the letters
                // typed in the last half second.
                let now = web_sys::js_sys::Date::now();
                let (mut buffer, at) = list.typed.get_value();
                if now - at > 500.0 {
                    buffer.clear();
                }
                buffer.push_str(&k.to_lowercase());
                list.typed.set_value((buffer.clone(), now));
                let start = here.map_or(0, |at| if buffer.chars().count() == 1 { at + 1 } else { at });
                (0..options.len())
                    .map(|i| (start + i) % options.len())
                    .find(|&i| !options[i].1 && options[i].2.starts_with(&buffer))
            }
            _ => return,
        };
        ev.prevent_default();
        let Some(to) = to else { return };
        let value = options[to].0.clone();
        list.highlighted.set(Some(value.clone()));
        if ev.shift_key() && many && key.starts_with("Arrow") {
            list.pick(value, true, false);
        }
    };
    view! {
        <div
            node_ref=list.content
            role="listbox"
            tabindex=move || if list.disabled.get() { "-1" } else { "0" }
            aria-label=label
            aria-labelledby=labelled_by
            aria-activedescendant=active
            aria-multiselectable=matches!(list.mode, SelectionMode::Multiple | SelectionMode::Extended).then_some("true")
            aria-disabled=move || list.disabled.get().then_some("true")
            aria-orientation=if list.horizontal { "horizontal" } else { "vertical" }
            data-slot="listbox-content"
            data-orientation=if list.horizontal { "horizontal" } else { "vertical" }
            style=list.columns.map(|columns| format!("--column-count: {columns}"))
            class=format!(
                "flex w-full flex-col gap-1 overflow-hidden outline-hidden data-[orientation=horizontal]:flex-row {class}",
            )
            on:focus=focus
            on:blur=move |_| list.highlighted.set(None)
            on:keydown=key
        >
            {children()}
        </div>
    }
}

#[derive(Clone, Copy)]
struct ItemCtx {
    checked: Memo<bool>,
}

/// One option. Its `value` is what the selection holds.
#[component]
pub fn ListboxItem(
    #[prop(into)] value: String,
    /// Shown but can't be picked; the arrow keys skip it.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    #[prop(optional)] variant: ListboxItemVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let list = expect_context::<ListCtx>();
    let mine = StoredValue::new(value.clone());
    let checked = Memo::new(move |_| mine.with_value(|mine| list.selected.get().contains(mine)));
    let lit = move || mine.with_value(|mine| list.highlighted.get().as_ref() == Some(mine));
    let off = move || disabled.get().unwrap_or(false) || list.disabled.get();
    provide_context(ItemCtx { checked });
    let tone = match variant {
        ListboxItemVariant::Default => {
            "text-foreground hover:bg-muted data-[state=checked]:bg-muted data-highlighted:bg-muted"
        }
        ListboxItemVariant::Destructive => {
            "text-destructive hover:bg-destructive/10 data-highlighted:bg-destructive/10 **:[svg]:text-destructive!"
        }
    };
    view! {
        <div
            role="option"
            id=list.option_id(&value)
            data-value=value
            aria-selected=move || (list.mode != SelectionMode::None).then(|| checked.get().to_string())
            aria-disabled=move || off().then_some("true")
            data-slot="listbox-item"
            data-state=move || if checked.get() { "checked" } else { "unchecked" }
            data-highlighted=move || lit().then_some("")
            data-disabled=move || off().then_some("")
            data-variant=if variant == ListboxItemVariant::Destructive { "destructive" } else { "default" }
            class=format!(
                "group/listbox-item relative flex cursor-pointer select-none items-center gap-2 rounded-[14px] px-2.5 py-2 text-sm outline-hidden data-disabled:pointer-events-none data-disabled:opacity-64 [&_svg:not([class*='size-'])]:size-3.5 [&_svg:not([class*='text-'])]:text-muted-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0 {tone} {class}",
            )
            on:click=move |ev| {
                if !off() {
                    list.pick(mine.get_value(), ev.shift_key(), ev.ctrl_key() || ev.meta_key());
                }
            }
        >
            {children()}
        </div>
    }
}

/// An item's label, cut with an ellipsis when it runs long.
#[component]
pub fn ListboxItemText(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span data-slot="listbox-item-text" class=format!("min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap {class}")>
            {children()}
        </span>
    }
}

/// A check on a selected item, or its children instead.
#[component]
pub fn ListboxItemIndicator(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let item = expect_context::<ItemCtx>();
    let class = format!("flex shrink-0 items-center justify-center [&_svg]:text-primary! {class}");
    view! {
        <Show when=move || item.checked.get()>
            <div data-slot="listbox-item-indicator" class=class.clone()>
                {match children.clone() {
                    Some(children) => Either::Left(children()),
                    None => Either::Right(view! { <Icon d=CHECK /> }),
                }}
            </div>
        </Show>
    }
}

/// Items under a heading. The heading names the group for screen readers
/// and isn't an option itself.
#[component]
pub fn ListboxItemGroup(
    #[prop(optional, into)] heading: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let list = expect_context::<ListCtx>();
    let label_id = heading.as_ref().map(|_| format!("{}-group-{}", list.id.get_value(), NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let heading_id = label_id.clone().unwrap_or_default();
    view! {
        <div role="group" aria-labelledby=label_id data-slot="listbox-item-group" class=format!("flex flex-col gap-1 {class}")>
            {heading.map(|heading| view! { <ListboxItemGroupLabel id=heading_id>{heading}</ListboxItemGroupLabel> })}
            {children()}
        </div>
    }
}

/// A group's heading, when you write it yourself.
#[component]
pub fn ListboxItemGroupLabel(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div id=id data-slot="listbox-item-group-label" class=format!("pointer-events-none px-2.5 py-2 text-sm font-medium text-muted-foreground {class}")>
            {children()}
        </div>
    }
}

/// A line in place of the rows when a filter leaves none.
#[component]
pub fn ListboxEmpty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div role="presentation" data-slot="listbox-empty" class=format!("px-2 py-1.5 text-center text-sm text-muted-foreground {class}")>
            {children()}
        </div>
    }
}

/// A keyboard shortcut at the end of a row.
#[component]
pub fn ListboxShortcut(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span data-slot="listbox-shortcut" class=format!("ms-auto text-xs tracking-widest text-muted-foreground {class}")>
            {children()}
        </span>
    }
}
