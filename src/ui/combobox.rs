use super::class::merge;
use super::icon::Icon;
use super::input_group::{InputGroup, InputGroupAddon, AddonAlign, GROUP_INPUT};
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use leptos::wasm_bindgen::JsCast;
use std::{fmt::Write, sync::atomic::{AtomicUsize, Ordering}};
use std::time::Duration;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const CHEVRON: &str = "M6 9l6 6 6-6";
const CHECK: &str = "M20 6 9 17l-5-5";
const X: &str = "M18 6 6 18M6 6l12 12";

/// How typed text narrows the options.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Match {
    /// The label contains the text anywhere, ignoring case.
    #[default]
    Contains,
    /// The label starts with the text.
    StartsWith,
}

/// How an animated picker shows and hides an option's selection mark.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ComboboxCheckAnimation {
    #[default]
    Draw,
    Pop,
}

impl ComboboxCheckAnimation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Draw => "draw",
            Self::Pop => "pop",
        }
    }
}

#[derive(Clone, Copy)]
struct CheckMotion(ComboboxCheckAnimation);

struct Entry {
    value: String,
    label: String,
    group: Option<usize>,
    disabled: MaybeProp<bool>,
}

/// The state every part of a combobox (or an autocomplete) shares.
#[derive(Clone, Copy)]
pub struct BoxCtx {
    pub(super) selected: Signal<Vec<String>>,
    pub(super) set: Callback<Vec<String>>,
    /// The text in the field.
    pub(super) query: RwSignal<String>,
    /// Whether the options are being narrowed by the text.
    pub(super) typing: RwSignal<bool>,
    pub(super) open: RwSignal<bool>,
    pub(super) highlighted: RwSignal<Option<String>>,
    entries: RwSignal<Vec<Entry>>,
    pub(super) multiple: bool,
    pub(super) auto_highlight: bool,
    /// An autocomplete: the typed text is the answer, and the arrow keys
    /// write the highlighted option into the field.
    pub(super) free: bool,
    pub(super) fill: bool,
    /// Picking an option leaves the typed text alone (for links).
    pub(super) preserve: bool,
    pub(super) matching: Match,
    pub(super) limit: Option<usize>,
    /// The text typed before the arrow keys wrote options into the field.
    pub(super) typed: StoredValue<String>,
    pub(super) disabled: Signal<bool>,
    pub(super) invalid: Signal<bool>,
    pub(super) id: StoredValue<String>,
    pub(super) content: NodeRef<leptos::html::Div>,
    trigger: NodeRef<leptos::html::Button>,
    selection_hold: StoredValue<Option<TimeoutHandle>>,
    pub(super) on_input: Option<Callback<String>>,
}

impl BoxCtx {
    pub(super) fn part(self, part: &str) -> String {
        format!("{}-{part}", self.id.get_value())
    }

    pub(super) fn option_id(self, value: &str) -> String {
        let mut id = self.part("option-");
        for byte in value.bytes() {
            if byte.is_ascii_alphanumeric() {
                id.push(char::from(byte));
            } else {
                let _ = write!(id, "_{byte:02X}");
            }
        }
        id
    }

    fn matches(self, label: &str) -> bool {
        if !self.typing.get() {
            return true;
        }
        let (label, query) = (label.to_lowercase(), self.query.get().to_lowercase());
        match self.matching {
            Match::Contains => label.contains(&query),
            Match::StartsWith => label.starts_with(&query),
        }
    }

    /// The values shown now, in order, at most `limit` of them.
    pub(super) fn shown(self) -> Vec<String> {
        self.entries.with(|entries| entries.iter()
            .filter(|entry| self.matches(&entry.label))
            .take(self.limit.unwrap_or(usize::MAX))
            .map(|entry| entry.value.clone())
            .collect())
    }

    fn available(self) -> Vec<String> {
        self.entries.with(|entries| entries.iter()
            .filter(|entry| self.matches(&entry.label))
            .take(self.limit.unwrap_or(usize::MAX))
            .filter(|entry| !entry.disabled.get().unwrap_or(false))
            .map(|entry| entry.value.clone())
            .collect())
    }

    fn active_option(self) -> Option<String> {
        if !self.open.get() {
            return None;
        }
        self.highlighted.get()
            .filter(|value| self.available().contains(value))
            .map(|value| self.option_id(&value))
    }

    pub(super) fn label_of(self, value: &str) -> String {
        self.entries.with(|entries| entries.iter().find(|entry| entry.value == value).map(|entry| entry.label.clone()))
            .unwrap_or_else(|| value.to_string())
    }

    /// The text the field shows: what was typed, or the picked option.
    pub(super) fn display(self) -> String {
        let query = self.query.get();
        if self.free && !self.multiple && !self.typing.get() && query.is_empty() {
            // A pick known before its options arrived shows once they do.
            return self.selected.get().first().map(|value| self.label_of(value)).unwrap_or_default();
        }
        if self.free || self.multiple || self.typing.get() {
            query
        } else {
            self.selected.get().first().map(|value| self.label_of(value)).unwrap_or_default()
        }
    }

    pub(super) fn pick(self, value: String) {
        if self.disabled.get_untracked() {
            return;
        }
        let now = self.selected.get_untracked();
        if self.multiple {
            let mut next = now;
            match next.iter().position(|v| *v == value) {
                Some(at) => {
                    next.remove(at);
                }
                None => next.push(value),
            }
            self.set.run(next);
            self.query.set(String::new());
            self.typing.set(false);
            return;
        }
        let label = self.label_of(&value);
        let selection_changed = !value.is_empty() && !now.contains(&value);
        // An empty value is a prompt row: picking it clears the choice.
        self.set.run(if value.is_empty() { Vec::new() } else { vec![value] });
        if self.free && !self.preserve {
            self.query.set(label.clone());
            self.typed.set_value(label.clone());
            if let Some(on_input) = self.on_input {
                on_input.run(label);
            }
        }
        if !selection_changed || !self.hold_for_check_animation() {
            self.close(true);
        }
    }

    pub(super) fn clear(self) {
        self.set.run(Vec::new());
        self.query.set(String::new());
        self.typed.set_value(String::new());
        if let Some(on_input) = self.on_input {
            on_input.run(String::new());
        }
        self.typing.set(false);
        self.highlighted.set(None);
    }

    fn close(self, restore_focus: bool) {
        self.stop_selection_hold();
        self.open.set(false);
        self.typing.set(false);
        self.highlighted.set(None);
        if restore_focus {
            if let Some(trigger) = self.trigger.get_untracked() {
                let _ = trigger.focus();
            }
        }
    }

    fn stop_selection_hold(self) {
        if let Some(handle) = self.selection_hold.try_update_value(Option::take).flatten() {
            handle.clear();
        }
    }

    fn hold_for_check_animation(self) -> bool {
        if self.free || !self.open.get_untracked() {
            return false;
        }
        let delay = self.content.get_untracked()
            .and_then(|panel| panel.get_attribute("data-combobox-check-animation"))
            .and_then(|animation| match animation.as_str() {
                "draw" => Some(250),
                "pop" => Some(180),
                _ => None,
            });
        let Some(delay) = delay else { return false };
        if !window().match_media("(prefers-reduced-motion: no-preference)").ok().flatten().is_some_and(|query| query.matches()) {
            return false;
        }
        self.stop_selection_hold();
        let timer = set_timeout_with_handle(move || {
            self.selection_hold.set_value(None);
            self.close(true);
        }, Duration::from_millis(delay));
        if let Ok(timer) = timer {
            self.selection_hold.set_value(Some(timer));
            true
        } else {
            false
        }
    }

    fn list(self) -> Option<web_sys::HtmlElement> {
        self.content.get_untracked()?.query_selector("[data-slot=combobox-list]").ok()??
            .dyn_into().ok()
    }

    fn scroll_highlight_into_view(self) {
        let Some(value) = self.highlighted.get_untracked() else { return };
        let (Some(list), Some(option)) = (self.list(), document().get_element_by_id(&self.option_id(&value))) else { return };
        let list_box = list.get_bounding_client_rect();
        let option_box = option.get_bounding_client_rect();
        let shift = if option_box.top() < list_box.top() {
            option_box.top() - list_box.top()
        } else {
            (option_box.bottom() - list_box.bottom()).max(0.0)
        };
        list.set_scroll_top(list.scroll_top() + shift.round() as i32);
    }

    /// Handles a keystroke in the field.
    pub(super) fn key(self, ev: &web_sys::KeyboardEvent) {
        if self.disabled.get_untracked() || ev.is_composing() || ev.default_prevented() {
            return;
        }
        let shown = untrack(|| self.available());
        let here = self.highlighted.get_untracked().and_then(|value| shown.iter().position(|v| *v == value));
        let go = |to: Option<usize>| {
            let value = to.map(|at| shown[at].clone());
            if self.free && self.fill {
                let text = value.as_deref().map(|v| self.label_of(v)).unwrap_or_else(|| self.typed.get_value());
                self.query.set(text);
            }
            self.highlighted.set(value);
            self.scroll_highlight_into_view();
        };
        match ev.key().as_str() {
            "ArrowDown" | "ArrowUp" if !self.open.get_untracked() => {
                ev.prevent_default();
                self.open.set(true);
                if !shown.is_empty() {
                    go(Some(if ev.key() == "ArrowUp" { shown.len() - 1 } else { 0 }));
                }
            }
            "ArrowDown" if !shown.is_empty() => {
                ev.prevent_default();
                go(match here {
                    Some(at) if at + 1 < shown.len() => Some(at + 1),
                    Some(_) if self.free => None,
                    Some(_) => Some(0),
                    None => Some(0),
                });
            }
            "ArrowUp" if !shown.is_empty() => {
                ev.prevent_default();
                go(match here {
                    Some(0) if self.free => None,
                    Some(0) | None => Some(shown.len() - 1),
                    Some(at) => Some(at - 1),
                });
            }
            "Home" | "End" if self.free && self.open.get_untracked() && !shown.is_empty() => {
                ev.prevent_default();
                go(Some(if ev.key() == "Home" { 0 } else { shown.len() - 1 }));
            }
            "Enter" => {
                if let (true, Some(at)) = (self.open.get_untracked(), here) {
                    ev.prevent_default();
                    self.pick(shown[at].clone());
                } else {
                    self.close(false);
                }
            }
            "Escape" => {
                if self.open.get_untracked() {
                    ev.prevent_default();
                    ev.stop_propagation();
                    if self.free {
                        self.query.set(self.typed.get_value());
                    }
                    self.close(true);
                } else if !self.multiple {
                    self.clear();
                }
            }
            "Backspace" if self.multiple && self.query.get_untracked().is_empty() => {
                let mut next = self.selected.get_untracked();
                if next.pop().is_some() {
                    self.set.run(next);
                }
            }
            _ => {}
        }
    }

    /// Handles typing in the field.
    pub(super) fn input(self, text: String) {
        self.stop_selection_hold();
        // Typing over a pick in an autocomplete lets go of it.
        if self.free && !self.multiple && !self.selected.get_untracked().is_empty() {
            self.set.run(Vec::new());
        }
        self.query.set(text.clone());
        self.typed.set_value(text.clone());
        self.typing.set(true);
        self.open.set(true);
        if let Some(on_input) = self.on_input {
            on_input.run(text);
        }
        let first = self.auto_highlight.then(|| untrack(|| self.available()).into_iter().next()).flatten();
        self.highlighted.set(first);
        if let Some(list) = self.list() {
            list.set_scroll_top(0);
        }
    }
}

/// The shared root of `Combobox` and `Autocomplete`.
#[allow(clippy::too_many_arguments)]
pub(super) fn root(
    selected: Signal<Vec<String>>,
    set: Callback<Vec<String>>,
    start_text: String,
    multiple: bool,
    auto_highlight: bool,
    free: bool,
    fill: bool,
    preserve: bool,
    matching: Match,
    limit: Option<usize>,
    disabled: Signal<bool>,
    invalid: Signal<bool>,
    on_input: Option<Callback<String>>,
    class: String,
    children: Children,
) -> impl IntoView {
    let owner = Owner::new();
    let ctx = BoxCtx {
        selected,
        set,
        query: RwSignal::new(start_text.clone()),
        typing: RwSignal::new(false),
        open: RwSignal::new(false),
        highlighted: RwSignal::new(None),
        entries: RwSignal::new(Vec::new()),
        multiple,
        auto_highlight,
        free,
        fill,
        preserve,
        matching,
        limit,
        typed: StoredValue::new(start_text),
        disabled,
        invalid,
        id: StoredValue::new(format!("combobox-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        content: NodeRef::new(),
        trigger: NodeRef::new(),
        selection_hold: StoredValue::new(None),
        on_input,
    };
    let view = owner.with(|| {
        provide_context(ctx);
        on_cleanup(move || ctx.stop_selection_hold());
        view! { <div data-slot="combobox" class=format!("contents {class}")>{children()}</div> }
    });
    OwnedView::new_with_owner(view, owner)
}

/// A text field with a list under it: typing narrows the list, and the
/// arrow keys or the pointer pick one option. With `multiple`, the picks
/// show as chips.
#[component]
pub fn Combobox(
    /// The values picked at the start.
    #[prop(optional)]
    default_value: &'static [&'static str],
    /// The picked values, when you keep them.
    #[prop(optional, into)]
    value: Option<Signal<Vec<String>>>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<String>>>,
    /// Several picks, shown as chips in a `ComboboxChips`.
    #[prop(optional)]
    multiple: bool,
    /// Highlights the first match as you type, so Enter picks it.
    #[prop(optional)]
    auto_highlight: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Marks the field invalid: a red border.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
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
    root(
        selected,
        set,
        String::new(),
        multiple,
        auto_highlight,
        false,
        false,
        false,
        Match::Contains,
        None,
        Signal::derive(move || disabled.get().unwrap_or(false)),
        Signal::derive(move || invalid.get().unwrap_or(false)),
        None,
        class,
        children,
    )
}

/// The field's height: `Sm` 28, `Md` 32 or `Lg` 36 pixels.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum FieldSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone, Copy)]
struct InContent;

thread_local! {
    static TEXT_CONTEXT: Option<web_sys::CanvasRenderingContext2d> = {
        document().create_element("canvas").ok()
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .and_then(|canvas| canvas.get_context("2d").ok().flatten())
            .and_then(|context| context.dyn_into().ok())
    };
}

fn selected_text_inset(input: &web_sys::HtmlInputElement, label: &str) -> Option<f64> {
    if label.trim().is_empty() {
        return None;
    }
    let font = window().get_computed_style(input).ok()??.get_property_value("font").ok()?;
    if font.is_empty() {
        return None;
    }
    TEXT_CONTEXT.with(|context| {
        let context = context.as_ref()?;
        context.set_font(&font);
        let metrics = context.measure_text(label).ok()?;
        // The input centers its font box. Balance the surplus above and
        // below these particular letters to center their visible bounds.
        let above = metrics.font_bounding_box_ascent() - metrics.actual_bounding_box_ascent();
        let below = metrics.font_bounding_box_descent() - metrics.actual_bounding_box_descent();
        let inset = above - below;
        let limit = f64::from(input.client_height()) / 4.0;
        inset.is_finite().then_some(inset.clamp(-limit, limit))
    })
}

/// The field. Outside `ComboboxContent` the list opens under it; inside, it
/// is the popup's own search field.
#[component]
pub fn ComboboxInput(
    /// Its accessible name.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] described_by: Option<String>,
    /// The chevron button that opens the list. On in a combobox, off in an
    /// autocomplete, when left out.
    #[prop(optional)]
    show_trigger: Option<bool>,
    /// A button that empties the field, in place of the chevron.
    #[prop(optional)]
    show_clear: bool,
    /// Animates the chosen text after a selection.
    #[prop(optional)] animated: bool,
    #[prop(optional)] size: FieldSize,
    #[prop(optional, into)] class: String,
    /// Addons, such as an icon at the start.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    let inside = use_context::<InContent>().is_some();
    let input = NodeRef::<leptos::html::Input>::new();
    if animated && !inside && !ctx.free && !ctx.multiple {
        Effect::new(move |previous: Option<Vec<String>>| {
            let selected = ctx.selected.get();
            if !selected.is_empty() && previous.is_some_and(|before| before != selected) {
                if let Some(input) = input.get_untracked() {
                    let _ = input.remove_attribute("data-overlay-value-enter");
                    let _ = input.offset_width();
                    let _ = input.set_attribute("data-overlay-value-enter", "");
                }
            }
            selected
        });
    }
    let selected_inset = RwSignal::new(0.0_f64);
    if !ctx.free && !ctx.multiple {
        let fonts_ready = RwSignal::new(false);
        if let Ok(ready) = document().fonts().ready() {
            leptos::task::spawn_local(async move {
                let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
                let _ = fonts_ready.try_set(true);
            });
        }
        Effect::new(move |_| {
            fonts_ready.track();
            let inset = if (inside && !ctx.open.get()) || ctx.typing.get() {
                None
            } else {
                input.get().and_then(|input| selected_text_inset(&input, &ctx.display()))
            };
            selected_inset.set(inset.unwrap_or_default());
        });
    }
    let anchor = (!inside).then(|| format!("anchor-name: --{}", ctx.id.get_value()));
    let show_trigger = show_trigger.unwrap_or(!ctx.free);
    let field_height = match size {
        FieldSize::Sm => "h-7",
        FieldSize::Md => "h-8",
        FieldSize::Lg => "h-9",
    };
    let has_value = move || if ctx.free { !ctx.query.get().is_empty() } else { !ctx.selected.get().is_empty() };
    // Keep inline addons within the field's height so the input can fill the row.
    let group_class = format!(
        "w-auto max-w-full {field_height} [&>[data-align=inline-start]]:py-0 [&>[data-align=inline-end]]:py-0 {class}",
    );
    view! {
        <InputGroup class=group_class attr:style=anchor>
            {children.map(|children| children())}
            <input
                node_ref=input
                id=id
                role="combobox"
                aria-label=label
                aria-describedby=described_by
                aria-autocomplete=if ctx.free && ctx.fill { "both" } else { "list" }
                aria-expanded=move || ctx.open.get().to_string()
                aria-controls=ctx.part("list")
                aria-activedescendant=move || ctx.active_option()
                aria-invalid=move || ctx.invalid.get().then_some("true")
                autocomplete="off"
                placeholder=placeholder
                disabled=move || ctx.disabled.get()
                data-slot="input-group-control"
                class=merge(GROUP_INPUT, "h-auto self-stretch")
                style:padding-block=move || {
                    let inset = selected_inset.get();
                    format!("{}px {}px", (-inset).max(0.0), inset.max(0.0))
                }
                prop:value=move || ctx.display()
                on:input=move |ev| ctx.input(event_target_value(&ev))
                on:keydown=move |ev| ctx.key(&ev)
                on:blur=move |_| ctx.close(false)
            />
            {(show_clear || show_trigger).then(|| view! {
            <InputGroupAddon align=AddonAlign::InlineEnd class="shrink-0">
                {show_clear
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                aria-label="Clear"
                                data-slot="combobox-clear"
                                hidden=move || !has_value()
                                disabled=move || ctx.disabled.get()
                                class="inline-flex size-6 items-center justify-center rounded-[8px] text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring disabled:opacity-50 [&_svg]:size-3.5"
                                on:pointerdown=|ev| ev.prevent_default()
                                on:click=move |ev| {
                                    ctx.clear();
                                    focus_field(&ev);
                                }
                            >
                                <Icon d=X />
                            </button>
                        }
                    })}
                {show_trigger
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                tabindex="-1"
                                aria-label=move || if ctx.open.get() { "Close options" } else { "Open" }
                                aria-expanded=move || ctx.open.get().to_string()
                                aria-controls=ctx.part("list")
                                data-slot="combobox-trigger"
                                hidden=move || show_clear && has_value()
                                disabled=move || ctx.disabled.get()
                                class="inline-flex size-6 items-center justify-center rounded-[8px] text-muted-foreground hover:bg-muted disabled:opacity-50 [&_svg]:size-4"
                                on:pointerdown=|ev| ev.prevent_default()
                                on:click=move |ev| {
                                    focus_field(&ev);
                                    if ctx.open.get_untracked() {
                                        ctx.close(false);
                                    } else {
                                        ctx.typing.set(false);
                                        ctx.open.set(true);
                                    }
                                }
                            >
                                <Icon d=CHEVRON />
                            </button>
                        }
                    })}
            </InputGroupAddon>
            })}
        </InputGroup>
    }
}

fn focus_field(ev: &web_sys::MouseEvent) {
    let field = ev
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|el| el.closest("[data-slot=input-group], [data-slot=combobox-chips]").ok().flatten())
        .and_then(|group| group.query_selector("input").ok().flatten())
        .and_then(|input| input.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(field) = field {
        let _ = field.focus();
    }
}

/// A button that opens the popup, for a combobox whose search field sits
/// inside `ComboboxContent`. Put a `ComboboxValue` in it.
#[component]
pub fn ComboboxTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    view! {
        <button
            node_ref=ctx.trigger
            type="button"
            aria-haspopup="listbox"
            aria-expanded=move || ctx.open.get().to_string()
            aria-controls=ctx.part("list")
            disabled=move || ctx.disabled.get()
            data-slot="combobox-trigger"
            style=format!("anchor-name: --{}", ctx.id.get_value())
            class=format!(
                "inline-flex h-8 min-w-0 max-w-full items-center justify-between gap-1.5 rounded-control border border-border bg-background px-2.5 text-sm font-medium outline-none hover:bg-muted focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50 dark:border-input dark:bg-input/30 [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground {class}",
            )
            on:pointerdown=|ev| ev.prevent_default()
            on:click=move |_| {
                if ctx.open.get_untracked() { ctx.close(true); } else { ctx.open.set(true); }
            }
        >
            {children()}
            <Icon d=CHEVRON />
        </button>
    }
}

/// The picked option's label, or `placeholder` before there is one.
#[component]
pub fn ComboboxValue(#[prop(optional, into)] placeholder: String) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    view! {
        <span class="min-w-0 truncate">
            {move || ctx.selected.get().first().map(|value| ctx.label_of(value)).unwrap_or_else(|| placeholder.clone())}
        </span>
    }
}

/// The popup under the field. It opens as people type or press the
/// chevron, and closes when the field loses focus or on Escape.
#[component]
pub fn ComboboxContent(
    /// Opts into popup motion and staggered options.
    #[prop(optional)] animated: bool,
    #[prop(optional)] check_animation: ComboboxCheckAnimation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    provide_context(InContent);
    if animated {
        provide_context(CheckMotion(check_animation));
    }
    Effect::new(move |_| {
        let open = ctx.open.get();
        let Some(panel) = ctx.content.get() else { return };
        let _ = if open { panel.show_popover() } else { panel.hide_popover() };
        if open {
            // A search field inside the popup takes focus.
            if let Some(field) = panel.query_selector("input").ok().flatten().and_then(|f| f.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = field.focus();
            }
            ctx.scroll_highlight_into_view();
        }
    });
    view! {
        <div
            node_ref=ctx.content
            popover="manual"
            data-slot="combobox-content"
            data-overlay-motion=animated.then_some("menu")
            data-combobox-check-animation=animated.then_some(check_animation.as_str())
            data-empty=move || ctx.shown().is_empty().then_some("")
            style=format!("position-anchor: --{}", ctx.id.get_value())
            class=format!(
                "group/combobox-content z-50 m-auto w-56 max-w-[calc(100dvw-1rem)] max-h-[min(20rem,calc(50dvh-2rem))] flex-col overflow-hidden rounded-[10px] border-0 bg-card p-0 text-foreground shadow-md ring-1 ring-foreground/10 open:flex
                 supports-[position-area:block-end]:m-0 supports-[position-area:block-end]:my-1.5 supports-[position-area:block-end]:w-[anchor-size(width)]
                 supports-[position-area:block-end]:[position-area:block-end_span-inline-end] supports-[position-area:block-end]:[position-try-fallbacks:flip-block,flip-inline,flip-block_flip-inline]
                 supports-[position-area:block-end]:supports-[max-height:stretch]:max-h-[stretch] supports-[position-area:block-end]:supports-[max-height:stretch]:[position-try-order:most-height]
                 *:data-[slot=input-group]:m-1 *:data-[slot=input-group]:mb-0 *:data-[slot=input-group]:h-8 *:data-[slot=input-group]:shrink-0 *:data-[slot=input-group]:border-input/30 *:data-[slot=input-group]:bg-input/30 {class}",
            )
            on:pointerdown=move |ev| {
                // Keep focus in the field, so a press on an option doesn't
                // close the list before the click lands.
                let in_field = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()).is_some();
                if !in_field {
                    ev.prevent_default();
                }
            }
        >
            {children()}
        </div>
    }
}

/// The options' list.
#[component]
pub fn ComboboxList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    view! {
        <div
            id=ctx.part("list")
            role="listbox"
            aria-multiselectable=ctx.multiple.then_some("true")
            data-slot="combobox-list"
            class=format!(
                "min-h-0 max-h-[15.75rem] scroll-py-1 overflow-y-auto overscroll-contain p-1 group-data-[empty]/combobox-content:p-0 {class}",
            )
        >
            {children()}
        </div>
    }
}

#[derive(Clone, Copy)]
struct GroupCtx {
    id: usize,
}

/// One option. It hides while the typed text doesn't match its `label`.
#[component]
pub fn ComboboxItem(
    #[prop(into)] value: String,
    /// The text matched and shown in the field. `value` when left out.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    let check_motion = use_context::<CheckMotion>();
    let group = use_context::<GroupCtx>().map(|group| group.id);
    let label = label.unwrap_or_else(|| value.clone());
    ctx.entries.update(|entries| entries.push(Entry { value: value.clone(), label, group, disabled }));
    let mine = StoredValue::new(value.clone());
    on_cleanup(move || {
        let value = mine.get_value();
        ctx.entries.update(|entries| {
            if let Some(at) = entries.iter().position(|entry| entry.value == value) {
                entries.remove(at);
            }
        });
    });
    let visible = Memo::new(move |_| mine.with_value(|mine| ctx.shown().contains(mine)));
    let checked = Memo::new(move |_| mine.with_value(|mine| ctx.selected.get().contains(mine)));
    let off = move || disabled.get().unwrap_or(false);
    let lit = move || !off() && mine.with_value(|mine| ctx.highlighted.get().as_ref() == Some(mine));
    view! {
        <div
            role="option"
            id=ctx.option_id(&value)
            data-value=value
            aria-selected=move || checked.get().to_string()
            aria-disabled=move || off().then_some("true")
            hidden=move || !visible.get()
            data-slot="combobox-item"
            data-overlay-row=""
            data-highlighted=move || lit().then_some("")
            data-disabled=move || off().then_some("")
            class=format!(
                "group/combobox-item relative flex w-full cursor-default select-none items-center gap-2 rounded-[8px] py-1 pe-8 ps-1.5 text-sm outline-hidden data-highlighted:bg-muted data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg:not([class*='size-'])]:size-4 [&_svg]:pointer-events-none [&_svg]:shrink-0 {class}",
            )
            on:pointermove=move |_| {
                if !off() && !lit() {
                    ctx.highlighted.set(Some(mine.get_value()));
                }
            }
            on:click=move |_| {
                if !off() {
                    ctx.pick(mine.get_value());
                }
            }
        >
            {children()}
            {match (ctx.free, check_motion) {
                (true, _) => ().into_any(),
                (false, Some(CheckMotion(animation))) => view! {
                    <svg data-slot="combobox-check" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
                        class=match animation {
                            ComboboxCheckAnimation::Draw => "pointer-events-none absolute end-2 size-4 opacity-0 group-aria-selected/combobox-item:opacity-100 motion-safe:[stroke-dasharray:1] motion-safe:[stroke-dashoffset:1] motion-safe:transition-[stroke-dashoffset,opacity] motion-safe:duration-200 motion-safe:group-aria-selected/combobox-item:[stroke-dashoffset:0]",
                            ComboboxCheckAnimation::Pop => "pointer-events-none absolute end-2 size-4 opacity-0 group-aria-selected/combobox-item:opacity-100 motion-safe:scale-50 motion-safe:transition-[opacity,scale] motion-safe:duration-220 motion-safe:ease-[cubic-bezier(.2,1.4,.5,1)] motion-safe:group-aria-selected/combobox-item:scale-100",
                        }
                    ><path attr:pathLength="1" d=CHECK /></svg>
                }.into_any(),
                (false, None) => view! {
                    <Show when=move || checked.get()>
                        <span aria-hidden="true" class="pointer-events-none absolute end-2 flex size-4 items-center justify-center"><Icon d=CHECK /></span>
                    </Show>
                }.into_any(),
            }}
        </div>
    }
}

/// Options under a `ComboboxLabel`. Hidden while none of them match.
#[component]
pub fn ComboboxGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    provide_context(GroupCtx { id });
    let empty = Memo::new(move |_| {
        let shown = ctx.shown();
        ctx.entries.with(|entries| !entries.iter().any(|entry| entry.group == Some(id) && shown.contains(&entry.value)))
    });
    view! {
        <div role="group" aria-labelledby=format!("combobox-group-{id}") hidden=move || empty.get() data-slot="combobox-group"
            class=merge("[&:not(:has(~[data-slot=combobox-group]:not([hidden])))>[data-slot=combobox-separator]]:hidden", &class)>
            {children()}
        </div>
    }
}

/// A group's heading.
#[component]
pub fn ComboboxLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let id = use_context::<GroupCtx>().map(|group| format!("combobox-group-{}", group.id));
    view! {
        <div id=id data-slot="combobox-label" data-overlay-row="" class=format!("px-2 py-1.5 text-xs text-muted-foreground {class}")>
            {children()}
        </div>
    }
}

/// A line between groups.
#[component]
pub fn ComboboxSeparator() -> impl IntoView {
    view! { <div role="separator" data-slot="combobox-separator" data-overlay-row="" class="-mx-1 my-1 h-px bg-border" /> }
}

/// What the popup says when nothing matches.
#[component]
pub fn ComboboxEmpty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="combobox-empty"
            role="status"
            class=format!(
                "hidden w-full justify-center px-2 py-2 text-center text-sm text-muted-foreground group-data-[empty]/combobox-content:flex {class}",
            )
        >
            {children()}
        </div>
    }
}

/// The field of a `multiple` combobox: a chip for every pick, each with a
/// remove button, then a `ComboboxChipsInput`. The list opens under the
/// whole row.
#[component]
pub fn ComboboxChips(
    #[prop(optional, into)] class: String,
    /// Formats the accessible name of a chip's remove button from its visible label.
    #[prop(optional, into)] remove_label: Option<Callback<String, String>>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    let chips = move || {
        ctx.selected
            .get()
            .into_iter()
            .map(|value| {
                let label = ctx.label_of(&value);
                let title = label.clone();
                let remove_name = remove_label.map_or_else(
                    || format!("Remove {label}"),
                    |format| format.run(label.clone()),
                );
                let remove = move |ev: web_sys::MouseEvent| {
                    if ev.detail() == 0 {
                        focus_field(&ev);
                    }
                    let mut next = ctx.selected.get_untracked();
                    next.retain(|v| *v != value);
                    ctx.set.run(next);
                };
                view! {
                    <span
                        data-slot="combobox-chip"
                        class="flex h-6 w-fit max-w-full min-w-0 items-center gap-0.5 rounded-[6px] bg-muted ps-1.5 text-xs font-medium text-foreground"
                    >
                        <span class="min-w-0 truncate" title=title>{label}</span>
                        <button
                            type="button"
                            aria-label=remove_name
                            data-slot="combobox-chip-remove"
                            disabled=move || ctx.disabled.get()
                            class="inline-flex size-6 shrink-0 items-center justify-center rounded-[6px] opacity-60 hover:opacity-100 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-ring [&_svg]:size-3"
                            on:pointerdown=|ev| ev.prevent_default()
                            on:click=remove
                        >
                            <Icon d=X />
                        </button>
                    </span>
                }
            })
            .collect_view()
    };
    view! {
        <div
            data-slot="combobox-chips"
            style=format!("anchor-name: --{}", ctx.id.get_value())
            class=format!(
                "flex min-h-8 min-w-0 max-w-full flex-wrap items-center gap-1 rounded-control border border-input bg-transparent bg-clip-padding px-2.5 py-1 text-sm transition-colors focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 has-[[data-slot=combobox-chip]]:px-1 has-aria-invalid:border-destructive has-aria-invalid:ring-3 has-aria-invalid:ring-destructive/20 has-[:disabled]:opacity-50 dark:bg-input/30 {class}",
            )
        >
            {chips}
            {children()}
        </div>
    }
}

/// The text field at the end of a `ComboboxChips` row.
#[component]
pub fn ComboboxChipsInput(
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] id: Option<String>,
) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    view! {
        <input
            id=id
            role="combobox"
            aria-label=label
            aria-autocomplete="list"
            aria-expanded=move || ctx.open.get().to_string()
            aria-controls=ctx.part("list")
            aria-activedescendant=move || ctx.active_option()
            aria-invalid=move || ctx.invalid.get().then_some("true")
            autocomplete="off"
            placeholder=placeholder
            disabled=move || ctx.disabled.get()
            data-slot="combobox-chip-input"
            class="min-w-0 flex-1 basis-20 bg-transparent outline-none placeholder:text-muted-foreground"
            prop:value=move || ctx.query.get()
            on:input=move |ev| ctx.input(event_target_value(&ev))
            on:keydown=move |ev| ctx.key(&ev)
            on:focus=move |_| ctx.open.set(true)
            on:blur=move |_| ctx.close(false)
        />
    }
}
