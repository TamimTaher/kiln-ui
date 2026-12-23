use super::button::{Button, Variant};
use super::icon::Icon;
use super::input::FIELD;
use super::panel_size::MeasuredPanels;
use leptos::html::{Fieldset, Form};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const CHECK: &str = "M20 6 9 17l-5-5";

/// Keys that pick a choice, shown at the end of each row.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Shortcuts {
    #[default]
    Off,
    /// A, B, C…
    Letters,
    /// 1, 2, 3… up to 9.
    Numbers,
}

impl Shortcuts {
    fn key(self, index: usize) -> Option<String> {
        match self {
            Shortcuts::Off => None,
            Shortcuts::Letters => (index < 26).then(|| char::from(b'A' + index as u8).to_string()),
            Shortcuts::Numbers => (index < 9).then(|| (index + 1).to_string()),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ItemStatus {
    #[default]
    Unanswered,
    Answered,
    Skipped,
}

impl ItemStatus {
    fn as_str(self) -> &'static str {
        match self {
            ItemStatus::Unanswered => "unanswered",
            ItemStatus::Answered => "answered",
            ItemStatus::Skipped => "skipped",
        }
    }
}

/// A question as the questionnaire sees it.
#[derive(Clone)]
struct Entry {
    name: String,
    required: bool,
    disabled: Signal<bool>,
    status: RwSignal<ItemStatus>,
    missing: RwSignal<bool>,
    node: NodeRef<Fieldset>,
    /// Re-reads the answers from the page. `true` also forgets a skip.
    refresh: Callback<bool>,
}

#[derive(Clone, Copy)]
struct Ctx {
    /// Every question, in the order they render.
    items: RwSignal<Vec<Entry>>,
    current: RwSignal<Option<String>>,
    shortcuts: Signal<Shortcuts>,
    on_item_change: Option<Callback<String>>,
    form: NodeRef<Form>,
    lock: bool,
    animated: bool,
    backward: RwSignal<bool>,
    displayed: RwSignal<Option<String>>,
}

impl Ctx {
    /// The questions that count: disabled ones are left out.
    fn enabled(&self) -> Vec<Entry> {
        self.items.with(|items| items.iter().filter(|e| !e.disabled.get()).cloned().collect())
    }
    /// The current question's index among the enabled ones, and that list.
    fn position(&self) -> (usize, Vec<Entry>) {
        let list = self.enabled();
        let index = self
            .current
            .with(|name| name.as_ref().and_then(|name| list.iter().position(|e| &e.name == name)))
            .unwrap_or(0);
        (index, list)
    }
    fn active(&self) -> Option<Entry> {
        let (index, list) = self.position();
        list.into_iter().nth(index)
    }
    fn move_to(&self, name: String) {
        if self.animated {
            let (index, list) = self.position();
            if let Some(next) = list.iter().position(|entry| entry.name == name) {
                self.backward.set(next < index);
            }
        }
        self.current.set(Some(name));
    }
    fn go(&self, entry: &Entry) {
        self.move_to(entry.name.clone());
        if let Some(on_item_change) = self.on_item_change {
            on_item_change.run(entry.name.clone());
        }
        if !self.animated { focus(entry.node); }
    }
    fn step(&self, by: isize) {
        let (index, list) = self.position();
        if let Some(entry) = index.checked_add_signed(by).and_then(|i| list.get(i)) {
            self.go(entry);
        }
    }
    /// Next, or submit on the last question, once this one is answered.
    fn advance(&self) {
        let (index, list) = self.position();
        let Some(entry) = list.get(index) else { return };
        if entry.status.get() == ItemStatus::Unanswered {
            entry.missing.set(true);
        } else if let Some(next) = list.get(index + 1) {
            self.go(next);
        } else if let Some(form) = self.form.get() {
            let _ = form.request_submit();
        }
    }
}

/// Shows the question now instead of at the next render, so focus lands on
/// it before the next key press.
fn focus(node: NodeRef<Fieldset>) {
    if let Some(node) = node.get_untracked() {
        let _ = node.remove_attribute("hidden");
        let _ = node.focus();
    }
}

fn inputs(root: &web_sys::Element, selector: &str) -> Vec<web_sys::HtmlInputElement> {
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlInputElement>().ok())
        .collect()
}

/// Every name and value the form would post, in order.
fn answers(form: &web_sys::HtmlFormElement) -> Vec<(String, String)> {
    let Ok(data) = web_sys::FormData::new_with_form(form) else { return Vec::new() };
    let Ok(Some(entries)) = web_sys::js_sys::try_iter(&data) else { return Vec::new() };
    entries
        .flatten()
        .filter_map(|pair| {
            let pair = web_sys::js_sys::Array::from(&pair);
            Some((pair.get(0).as_string()?, pair.get(1).as_string()?))
        })
        .collect()
}

/// Where the questionnaire is, for a progress display of your own.
#[derive(Clone, Copy)]
pub struct QuestionnaireState {
    /// The current question's number, from 1.
    pub current: Signal<usize>,
    /// How many questions count, leaving out disabled ones.
    pub total: Signal<usize>,
    pub status: Signal<ItemStatus>,
}

/// Reads the questionnaire around it. Call it inside a `Questionnaire`.
pub fn use_questionnaire() -> QuestionnaireState {
    let ctx = expect_context::<Ctx>();
    QuestionnaireState {
        current: Signal::derive(move || ctx.position().0 + 1),
        total: Signal::derive(move || ctx.enabled().len()),
        status: Signal::derive(move || ctx.active().map(|e| e.status.get()).unwrap_or_default()),
    }
}

/// One question at a time, all in one `<form>`. Every question stays on the
/// page, hidden when it isn't current, so the whole form submits together.
/// Each needs an answer or a skip before Next moves on; `required` takes the
/// Skip button away.
#[component]
pub fn Questionnaire(
    /// The current question's name, when you hold it. Pair it with
    /// `on_item_change`. Setting it moves focus to that question.
    #[prop(optional, into)]
    item: Option<Signal<String>>,
    /// The question to open on. The first one when left out.
    #[prop(optional, into)]
    default_item: Option<String>,
    #[prop(optional, into)] on_item_change: Option<Callback<String>>,
    #[prop(optional, into)] shortcuts: MaybeProp<Shortcuts>,
    /// Disable Next and Submit until the current question is answered or
    /// skipped. Otherwise they stay enabled and show the error when pressed.
    #[prop(optional)]
    disable_until_answered: bool,
    /// Slides each question out before bringing in the next from its direction.
    #[prop(optional)] animated: bool,
    /// Runs with every name and value once all questions are answered or
    /// skipped. Without it, the form submits the normal way.
    #[prop(optional, into)]
    on_submit: Option<Callback<Vec<(String, String)>>>,
    /// Runs after a reset button puts the answers back.
    #[prop(optional, into)]
    on_reset: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let form = NodeRef::<Form>::new();
    let current = RwSignal::new(item.map(|item| item.get_untracked()).or(default_item.clone()));
    let ctx = Ctx {
        items: RwSignal::new(Vec::new()),
        current,
        shortcuts: Signal::derive(move || shortcuts.get().unwrap_or_default()),
        on_item_change,
        form,
        lock: disable_until_answered,
        animated,
        backward: RwSignal::new(false),
        displayed: RwSignal::new(None),
    };
    provide_context(ctx);
    if let Some(item) = item {
        Effect::new(move |_| {
            let name = item.get();
            if current.get_untracked().as_deref() != Some(name.as_str()) {
                ctx.move_to(name.clone());
                if let Some(entry) = ctx.items.with_untracked(|items| items.iter().find(|e| e.name == name).cloned()) {
                    if !ctx.animated { focus(entry.node); }
                }
            }
        });
    }
    if animated {
        let pending = StoredValue::new(None::<TimeoutHandle>);
        let clear = move || {
            if let Some(handle) = pending.try_update_value(Option::take).flatten() {
                handle.clear();
            }
        };
        Effect::new(move |previous: Option<()>| {
            let name = ctx.active().map(|entry| entry.name);
            if previous.is_none() {
                ctx.displayed.set(name);
                return;
            }
            if name == ctx.displayed.get_untracked() {
                clear();
                return;
            }
            let finish = move || {
                pending.set_value(None);
                let active = untrack(|| ctx.active());
                ctx.displayed.set(active.as_ref().map(|entry| entry.name.clone()));
                if let Some(entry) = active {
                    request_animation_frame(move || {
                        if ctx.displayed.try_with_untracked(|name| name.as_ref() == Some(&entry.name)) == Some(true) {
                            focus(entry.node);
                        }
                    });
                }
            };
            let reduce = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches());
            if reduce {
                clear();
                finish();
            } else if pending.with_value(Option::is_none) {
                match set_timeout_with_handle(finish, Duration::from_millis(150)) {
                    Ok(handle) => pending.set_value(Some(handle)),
                    Err(_) => finish(),
                }
            }
        });
        on_cleanup(clear);
    }
    let default_item = StoredValue::new(default_item);

    let on_submit_event = move |ev: leptos::ev::SubmitEvent| {
        untrack(|| {
            if let Some(gap) = ctx.enabled().into_iter().find(|e| e.status.get() == ItemStatus::Unanswered) {
                ev.prevent_default();
                gap.missing.set(true);
                ctx.go(&gap);
                return;
            }
            if let Some(on_submit) = on_submit {
                ev.prevent_default();
                if let Some(form) = form.get() {
                    on_submit.run(answers(&form));
                }
            }
        })
    };
    // The browser puts the values back after this event, so wait a task.
    let on_reset_event = move |_| {
        set_timeout(move || {
            untrack(|| {
                for entry in ctx.items.get() {
                    entry.missing.set(false);
                    entry.refresh.run(true);
                }
                let list = ctx.enabled();
                let start = default_item
                    .with_value(|name| name.as_ref().and_then(|name| list.iter().find(|e| &e.name == name).cloned()))
                    .or_else(|| list.first().cloned());
                if let Some(start) = start {
                    ctx.go(&start);
                }
                if let Some(on_reset) = on_reset {
                    on_reset.run(());
                }
            })
        }, std::time::Duration::ZERO);
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        untrack(|| {
            let Some(entry) = ctx.active() else { return };
            let Some(fieldset) = entry.node.get() else { return };
            let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
            let input = target.dyn_ref::<web_sys::HtmlInputElement>();
            let slot = target.get_attribute("data-slot").unwrap_or_default();
            let choice = slot == "questionnaire-choice-input";
            let text = (slot == "questionnaire-input").then(|| input.map(|i| i.value()).unwrap_or_default());
            let radio = choice && input.is_some_and(|i| i.type_() == "radio");
            let command = ev.ctrl_key() || ev.meta_key();
            let key = ev.key();
            match key.as_str() {
                "Enter" if command => {
                    ev.prevent_default();
                    ctx.advance();
                }
                "Enter" if (choice && input.is_some_and(|i| i.checked())) || text.is_some() => {
                    ev.prevent_default();
                    ctx.advance();
                }
                "ArrowDown" | "ArrowUp" if fieldset.contains(Some(&target)) && text.as_ref().is_none_or(String::is_empty) => {
                    let answers = inputs(
                        &fieldset,
                        "[data-slot=questionnaire-choice-input]:not(:disabled), [data-slot=questionnaire-input]:not(:disabled)",
                    );
                    if answers.is_empty() {
                        return;
                    }
                    let len = answers.len();
                    let down = key == "ArrowDown";
                    let next = match answers.iter().position(|a| a.is_same_node(Some(&target))) {
                        Some(i) if down => (i + 1) % len,
                        Some(i) => (i + len - 1) % len,
                        None if down => 0,
                        None => len - 1,
                    };
                    ev.prevent_default();
                    let _ = answers[next].focus();
                    // A single-answer question selects as it moves.
                    if answers[next].type_() == "radio" {
                        answers[next].click();
                    }
                }
                "ArrowLeft" if !radio && text.is_none() => {
                    ev.prevent_default();
                    ctx.step(-1);
                }
                "ArrowRight" if !radio && text.is_none() => {
                    ev.prevent_default();
                    if entry.status.get() != ItemStatus::Unanswered {
                        ctx.step(1);
                    }
                }
                _ if text.is_none() && !command && !ev.alt_key() && key.chars().count() == 1 && key.chars().all(char::is_alphanumeric) => {
                    let selector = format!("[data-shortcut=\"{}\"]", key.to_uppercase());
                    if let Some(choice) = inputs(&fieldset, &selector).into_iter().next() {
                        ev.prevent_default();
                        choice.click();
                    }
                }
                _ => {}
            }
        })
    };

    view! {
        <form
            node_ref=form
            data-slot="questionnaire"
            novalidate=true
            class=format!("flex min-w-0 flex-col gap-4 {class}")
            on:submit=on_submit_event
            on:reset=on_reset_event
            on:keydown=on_keydown
        >
            {children()}
        </form>
    }
}

/// Optional region that eases the height of the visible question.
#[component]
pub fn QuestionnairePanels(children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! { <MeasuredPanels animated=ctx.animated>{children()}</MeasuredPanels> }
}

#[derive(Clone)]
struct ItemCtx {
    name: String,
    multiple: bool,
    node: NodeRef<Fieldset>,
    /// Whether the typed answer counts. Picking a single choice turns it off.
    text_active: RwSignal<bool>,
    choices: StoredValue<usize>,
    missing: RwSignal<bool>,
    invalid: Signal<bool>,
    description_id: String,
    error_id: String,
}

/// One question: a fieldset named by its `QuestionnaireTitle`. Its choices
/// and typed answer submit under `name`.
#[component]
pub fn QuestionnaireItem(
    #[prop(into)] name: String,
    /// Takes the Skip button away.
    #[prop(optional)]
    required: bool,
    /// Checkboxes instead of radio buttons. Every checked value submits.
    #[prop(optional)]
    multiple: bool,
    /// Leaves the question out of the flow, the count and the submission.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Marks the answer wrong, such as after your own check on submit, and
    /// shows `QuestionnaireError`'s message.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional, into)] on_status_change: Option<Callback<ItemStatus>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let node = NodeRef::<Fieldset>::new();
    let status = RwSignal::new(ItemStatus::Unanswered);
    let missing = RwSignal::new(false);
    let text_active = RwSignal::new(false);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let invalid = Signal::derive(move || invalid.get().unwrap_or(false));

    let refresh = move |forget: bool| {
        let Some(fieldset) = node.get_untracked() else { return };
        let checked = fieldset.query_selector("input:checked").ok().flatten().is_some();
        let text = inputs(&fieldset, "[data-slot=questionnaire-input]")
            .first()
            .map(|input| input.value())
            .unwrap_or_default();
        if forget {
            text_active.set(!text.is_empty() && (multiple || !checked));
        }
        let answered = checked || (text_active.get_untracked() && !text.is_empty());
        if answered {
            missing.set(false);
            status.set(ItemStatus::Answered);
        } else if forget || status.get_untracked() != ItemStatus::Skipped {
            status.set(ItemStatus::Unanswered);
        }
    };
    // Read the starting answers once the fieldset is on the page.
    Effect::new(move |_| {
        if node.get().is_some() {
            refresh(true);
        }
    });
    if let Some(on_status_change) = on_status_change {
        Effect::new(move |previous: Option<ItemStatus>| {
            let now = status.get();
            if previous.is_some_and(|previous| previous != now) {
                on_status_change.run(now);
            }
            now
        });
    }

    ctx.items.update(|items| {
        items.push(Entry {
            name: name.clone(),
            required,
            disabled,
            status,
            missing,
            node,
            refresh: Callback::new(refresh),
        })
    });
    let description_id = format!("questionnaire-{id}-description");
    let error_id = format!("questionnaire-{id}-error");
    provide_context(ItemCtx {
        name: name.clone(),
        multiple,
        node,
        text_active,
        choices: StoredValue::new(0),
        missing,
        invalid,
        description_id: description_id.clone(),
        error_id: error_id.clone(),
    });
    let name = StoredValue::new(name);
    let active = move || ctx.active().is_some_and(|e| name.with_value(|name| e.name == *name));
    let visible = move || if ctx.animated {
        ctx.displayed.with(|shown| shown.as_ref().map_or_else(active, |shown| name.with_value(|name| shown == name)))
    } else {
        active()
    };
    let exiting = move || visible() && !active();

    view! {
        <fieldset
            node_ref=node
            data-slot="questionnaire-item"
            data-backward=move || (ctx.animated && ctx.backward.get()).then_some("")
            data-exiting=move || exiting().then_some("")
            data-status=move || status.get().as_str()
            data-required=required.then_some("")
            tabindex="-1"
            hidden=move || !visible()
            inert=exiting
            disabled=disabled
            aria-describedby=format!("{description_id} {error_id}")
            aria-invalid=move || (invalid.get() || missing.get()).then_some("true")
            class=format!("flex min-w-0 flex-col gap-4 border-0 p-0 outline-none {} {class}", if ctx.animated {
                "[--question-offset:1.5rem] rtl:[--question-offset:-1.5rem] data-backward:[--question-offset:-1.5rem] rtl:data-backward:[--question-offset:1.5rem] motion-safe:transition-[translate,opacity,filter] motion-safe:duration-300 motion-safe:ease-out motion-safe:starting:translate-x-(--question-offset) motion-safe:starting:opacity-0 motion-safe:starting:blur-[4px] motion-safe:data-exiting:translate-x-[calc(-1*var(--question-offset))] motion-safe:data-exiting:opacity-0 motion-safe:data-exiting:blur-[4px] motion-safe:data-exiting:duration-150"
            } else { "" })
            on:input=move |_| refresh(false)
            on:change=move |_| refresh(false)
        >
            {children()}
        </fieldset>
    }
}

/// The question, as the fieldset's legend.
#[component]
pub fn QuestionnaireTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <legend
            data-slot="questionnaire-title"
            class=format!("mb-1 text-base leading-snug font-medium text-pretty {class}")
        >
            {children()}
        </legend>
    }
}

#[component]
pub fn QuestionnaireDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let item = expect_context::<ItemCtx>();
    view! {
        <p
            id=item.description_id
            data-slot="questionnaire-description"
            class=format!("text-sm text-pretty text-muted-foreground {class}")
        >
            {children()}
        </p>
    }
}

#[component]
pub fn QuestionnaireChoices(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="questionnaire-choices" class=format!("grid min-w-0 gap-2 {class}")>
            {children()}
        </div>
    }
}

/// A choice row: a radio button, or a checkbox in a `multiple` question.
#[component]
pub fn QuestionnaireChoice(
    #[prop(into)] value: String,
    #[prop(optional)] default_checked: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let item = expect_context::<ItemCtx>();
    let index = item.choices.get_value();
    item.choices.set_value(index + 1);
    let key = Signal::derive(move || ctx.shortcuts.get().key(index));
    let multiple = item.multiple;
    let kind = if multiple { "checkbox" } else { "radio" };
    let text_active = item.text_active;
    let indicator = format!(
        "pointer-events-none mt-0.5 flex size-4 shrink-0 items-center justify-center border border-input bg-input/30 text-primary-foreground group-has-[:checked]/choice:border-primary group-has-[:checked]/choice:bg-primary {}",
        if multiple { "rounded-[4px]" } else { "rounded-full" },
    );

    view! {
        <label
            data-slot="questionnaire-choice"
            data-type=kind
            class=format!(
                "group/choice relative flex min-h-11 cursor-pointer items-start gap-2.5 rounded-control border border-border px-3 py-2.5 text-sm transition-colors select-none has-[:checked]:border-foreground/40 has-[:checked]:bg-muted has-[:focus-visible]:border-ring has-[:focus-visible]:ring-3 has-[:focus-visible]:ring-ring/50 has-[:disabled]:pointer-events-none has-[:disabled]:opacity-50 dark:border-input dark:bg-input/20 dark:has-[:checked]:bg-muted {class}",
            )
        >
            <input
                r#type=kind
                name=item.name
                value=value
                checked=default_checked
                disabled=disabled
                data-slot="questionnaire-choice-input"
                data-shortcut=key
                aria-keyshortcuts=key
                class="absolute inset-0 z-10 size-full cursor-pointer opacity-0"
                on:change=move |_| {
                    if !multiple {
                        text_active.set(false);
                    }
                }
            />
            <span aria-hidden="true" data-slot="questionnaire-choice-indicator" class=indicator>
                {if multiple {
                    view! {
                        <span class="hidden group-has-[:checked]/choice:block [&_svg]:size-3.5">
                            <Icon d=CHECK />
                        </span>
                    }
                        .into_any()
                } else {
                    view! { <span class="hidden size-2 rounded-full bg-current group-has-[:checked]/choice:block"></span> }
                        .into_any()
                }}
            </span>
            <span data-slot="questionnaire-choice-label" class="flex min-w-0 flex-1 flex-col leading-snug">
                {children()}
            </span>
            {move || {
                key.get()
                    .map(|key| {
                        view! {
                            <span
                                aria-hidden="true"
                                data-slot="questionnaire-choice-shortcut"
                                class="pointer-events-none ms-auto inline-flex size-5 shrink-0 items-center justify-center rounded-[8px] border border-border bg-background text-[10px] leading-none font-medium text-muted-foreground dark:border-input"
                            >
                                {key}
                            </span>
                        }
                    })
            }}
        </label>
    }
}

/// A typed answer. In a single-answer question, typing clears the chosen
/// choice and the text submits in its place; picking a choice again leaves
/// the text on screen but out of the submission.
#[component]
pub fn QuestionnaireInput(
    /// Names the field for screen readers, since it has no visible label.
    #[prop(into)]
    label: String,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let item = expect_context::<ItemCtx>();
    let (multiple, node, text_active) = (item.multiple, item.node, item.text_active);
    view! {
        <input
            r#type="text"
            data-slot="questionnaire-input"
            name=item.name
            aria-label=label
            placeholder=placeholder
            value=default_value
            // An empty `form` takes the field out of the submission.
            form=move || (!text_active.get()).then_some("")
            class=format!("h-8 {FIELD} {class}")
            on:input=move |_| {
                text_active.set(true);
                if let Some(fieldset) = node.get_untracked().filter(|_| !multiple) {
                    for radio in inputs(&fieldset, "input[type=radio]") {
                        radio.set_checked(false);
                    }
                }
            }
        />
    }
}

/// Says why Next didn't move on, or shows `message` when the item is
/// `invalid`.
#[component]
pub fn QuestionnaireError(
    #[prop(optional, into)] message: MaybeProp<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let item = expect_context::<ItemCtx>();
    let (missing, invalid) = (item.missing, item.invalid);
    view! {
        <p
            id=item.error_id
            role="alert"
            data-slot="questionnaire-error"
            class=format!("text-sm text-destructive empty:hidden {class}")
        >
            {move || {
                if invalid.get() {
                    message.get().unwrap_or_else(|| "Check this answer.".to_string())
                } else if missing.get() {
                    "Choose an answer to continue.".to_string()
                } else {
                    String::new()
                }
            }}
        </p>
    }
}

/// "Question 2 of 3", as a progress bar in a polite live region. Pass
/// children to draw it your own way; read the numbers with
/// `use_questionnaire`.
#[component]
pub fn QuestionnaireProgress(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = use_questionnaire();
    let text = move || format!("Question {} of {}", state.current.get(), state.total.get());
    let class = match children {
        Some(_) => class,
        None => format!("w-fit text-xs font-medium tabular-nums text-muted-foreground {class}"),
    };
    view! {
        <div
            role="progressbar"
            data-slot="questionnaire-progress"
            aria-label="Questionnaire progress"
            aria-live="polite"
            aria-valuemin="1"
            aria-valuemax=move || state.total.get()
            aria-valuenow=move || state.current.get()
            aria-valuetext=text
            class=class
        >
            {match children {
                Some(children) => children().into_any(),
                None => text.into_any(),
            }}
        </div>
    }
}

/// Holds Previous, Skip and Next or Submit, each in its own column.
#[component]
pub fn QuestionnaireActions(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="questionnaire-actions"
            class=format!("grid min-h-11 w-full grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-2 {class}")
        >
            {children()}
        </div>
    }
}

fn hidden_unless(show: bool) -> Option<&'static str> {
    (!show).then_some("")
}

/// Back one question. Hidden on the first.
#[component]
pub fn QuestionnairePrevious(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <Button
            variant=Variant::Outline
            class="col-start-1 row-start-1 justify-self-start"
            attr:data-slot="questionnaire-previous"
            attr:hidden=move || hidden_unless(ctx.position().0 > 0)
            on:click=move |_| untrack(|| ctx.step(-1))
        >
            {children.map_or_else(|| "Previous".into_any(), |c| c().into_any())}
        </Button>
    }
}

/// Clears the current answer and moves on. Hidden on `required` questions.
#[component]
pub fn QuestionnaireSkip(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let skip = move |_| {
        untrack(|| {
            let Some(entry) = ctx.active() else { return };
            if let Some(fieldset) = entry.node.get() {
                for input in inputs(&fieldset, "input") {
                    if matches!(input.type_().as_str(), "radio" | "checkbox") {
                        input.set_checked(false);
                    } else {
                        input.set_value("");
                    }
                }
            }
            entry.refresh.run(true);
            entry.status.set(ItemStatus::Skipped);
            entry.missing.set(false);
            ctx.advance();
        })
    };
    view! {
        <Button
            variant=Variant::Outline
            class="col-start-2 row-start-1 justify-self-end"
            attr:data-slot="questionnaire-skip"
            attr:hidden=move || hidden_unless(ctx.active().is_some_and(|e| !e.required))
            on:click=skip
        >
            {children.map_or_else(|| "Skip".into_any(), |c| c().into_any())}
        </Button>
    }
}

/// On to the next question. Hidden on the last, where Submit shows.
#[component]
pub fn QuestionnaireNext(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let state = use_questionnaire();
    view! {
        <Button
            class="col-start-3 row-start-1 justify-self-end"
            disabled=Signal::derive(move || ctx.lock && state.status.get() == ItemStatus::Unanswered)
            attr:data-slot="questionnaire-next"
            attr:data-status=move || state.status.get().as_str()
            attr:hidden=move || hidden_unless(state.current.get() != state.total.get())
            on:click=move |_| untrack(|| ctx.advance())
        >
            {children.map_or_else(|| "Next".into_any(), |c| c().into_any())}
        </Button>
    }
}

/// Submits the form. Shown on the last question only.
#[component]
pub fn QuestionnaireSubmit(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let state = use_questionnaire();
    view! {
        <Button
            class="col-start-3 row-start-1 justify-self-end"
            disabled=Signal::derive(move || ctx.lock && state.status.get() == ItemStatus::Unanswered)
            attr:data-slot="questionnaire-submit"
            attr:data-status=move || state.status.get().as_str()
            attr:hidden=move || hidden_unless(state.current.get() == state.total.get())
            on:click=move |_| {
                if let Some(form) = ctx.form.get_untracked() {
                    let _ = form.request_submit();
                }
            }
        >
            {children.map_or_else(|| "Submit".into_any(), |c| c().into_any())}
        </Button>
    }
}

#[cfg(test)]
mod tests {
    use super::Shortcuts;

    #[test]
    fn shortcut_keys() {
        assert_eq!(Shortcuts::Letters.key(0).as_deref(), Some("A"));
        assert_eq!(Shortcuts::Letters.key(2).as_deref(), Some("C"));
        assert_eq!(Shortcuts::Numbers.key(0).as_deref(), Some("1"));
        assert_eq!(Shortcuts::Numbers.key(9), None);
        assert_eq!(Shortcuts::Off.key(0), None);
    }
}
