use super::icon::Icon;
use leptos::html::Input;
use leptos::prelude::*;

const X: &str = "M6 6l12 12M18 6L6 18";

/// A list of tags, from an array of `&str` or a `Vec<String>`.
#[derive(Clone, Default)]
pub struct Tags(pub Vec<String>);

impl<const N: usize> From<[&str; N]> for Tags {
    fn from(tags: [&str; N]) -> Self {
        Tags(tags.iter().map(|tag| tag.to_string()).collect())
    }
}

impl From<Vec<String>> for Tags {
    fn from(tags: Vec<String>) -> Self {
        Tags(tags)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum TagsInputSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl TagsInputSize {
    /// (box, input, chip)
    fn classes(self) -> (&'static str, &'static str, &'static str) {
        match self {
            TagsInputSize::Sm => ("p-0.5", "h-6 text-xs", "h-5 text-xs"),
            TagsInputSize::Md => ("p-1", "h-7 text-sm", "h-6 text-xs"),
            TagsInputSize::Lg => ("p-1", "h-8 text-sm", "h-7 text-sm"),
        }
    }
}

/// A text field where each entry becomes a removable chip.
///
/// Enter or a delimiter (a comma by default) turns the typed text into a tag.
/// Backspace in an empty field highlights the last tag and a second Backspace
/// removes it; the arrow keys move the highlight. Empty and repeated tags are
/// never added.
///
/// Built as chips beside a real `<input>`, so a `<label for>` pointing at
/// `id` names it, and phone keyboards and input methods work as usual.
#[component]
pub fn TagsInput(
    /// The tags, when you hold them. Pair it with `on_change`.
    #[prop(optional, into)]
    value: Option<Signal<Vec<String>>>,
    /// The starting tags, when the field holds them: `["React", "Solid"]`.
    #[prop(optional, into)]
    default_value: Tags,
    /// Runs with the whole list after every add or remove.
    #[prop(optional, into)]
    on_change: Option<Callback<Vec<String>>>,
    /// Shown in the empty field.
    #[prop(optional, into)]
    placeholder: String,
    /// The input's id, for a `<label for>`.
    #[prop(optional, into)]
    id: Option<String>,
    /// Posts the tags with a form, joined by ", ".
    #[prop(optional, into)]
    name: Option<String>,
    /// At most this many tags. Further text waits in the field.
    #[prop(optional)]
    max: Option<usize>,
    /// At most this many characters per tag. A longer paste is cut.
    #[prop(optional)]
    max_length: Option<usize>,
    /// Characters that end a tag as they are typed. A comma by default.
    #[prop(default = &[','])]
    delimiters: &'static [char],
    /// Split pasted text on the delimiters into several tags.
    #[prop(optional)]
    add_on_paste: bool,
    /// Text left in the field becomes a tag when focus leaves.
    #[prop(optional)]
    add_on_blur: bool,
    /// Rewrites each entry before it is checked, such as trimming or lowercasing.
    #[prop(optional, into)]
    sanitize: Option<Callback<String, String>>,
    /// Return false to refuse an entry. Repeats are refused regardless.
    #[prop(optional, into)]
    validate: Option<Callback<String, bool>>,
    /// Runs with an entry that was refused, then the field empties.
    #[prop(optional, into)]
    on_invalid: Option<Callback<String>>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Red border and `aria-invalid`, for a list that breaks a rule.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] size: TagsInputSize,
    /// Extra classes for the box, such as a width.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let start = value.map(|value| value.get_untracked()).unwrap_or(default_value.0);
    let tags = RwSignal::new(start);
    if let Some(value) = value {
        Effect::new(move |_| tags.set(value.get()));
    }
    let highlighted = RwSignal::new(None::<usize>);
    let announcement = RwSignal::new(String::new());
    let pasting = StoredValue::new(false);
    let input = NodeRef::<Input>::new();
    let disabled = move || disabled.get().unwrap_or(false);
    let invalid = move || invalid.get().unwrap_or(false);

    let changed = move |message: String| {
        announcement.set(message);
        if let Some(on_change) = on_change {
            on_change.run(tags.get_untracked());
        }
    };
    let remove = move |index: usize| {
        let Some(tag) = tags.with_untracked(|tags| tags.get(index).cloned()) else { return };
        tags.update(|tags| {
            tags.remove(index);
        });
        highlighted.set(None);
        changed(format!("Removed {tag}"));
    };
    // Tries to add one entry. Returns false when the list is full, in which
    // case the text should stay in the field.
    let add = move |raw: &str| -> bool {
        let entry = raw.trim().to_string();
        let entry = match sanitize {
            Some(sanitize) => sanitize.run(entry),
            None => entry,
        };
        if entry.is_empty() {
            return true;
        }
        if max.is_some_and(|max| tags.with_untracked(Vec::len) >= max) {
            return false;
        }
        let repeat = tags.with_untracked(|tags| tags.contains(&entry));
        if repeat || validate.is_some_and(|validate| !validate.run(entry.clone())) {
            if let Some(on_invalid) = on_invalid {
                on_invalid.run(entry);
            }
            return true;
        }
        tags.update(|tags| tags.push(entry.clone()));
        changed(format!("Added {entry}"));
        true
    };
    let set_field = move |text: &str| {
        if let Some(input) = input.get() {
            input.set_value(text);
        }
    };
    // Adds every finished entry in `text`; returns what is left to type.
    let commit = move |text: &str, last_is_finished: bool| -> String {
        let mut parts: Vec<&str> = text.split(|c| delimiters.contains(&c)).collect();
        let rest = if last_is_finished { "" } else { parts.pop().unwrap_or("") };
        let mut waiting = Vec::new();
        for part in parts {
            if !add(part) {
                waiting.push(part.trim());
            }
        }
        waiting.push(rest.trim_start());
        waiting.retain(|part| !part.is_empty());
        waiting.join(", ")
    };

    let on_input = move |ev: leptos::ev::Event| {
        highlighted.set(None);
        let text = event_target_value(&ev);
        let pasted = std::mem::replace(&mut *pasting.write_value(), false);
        // Typing a delimiter ends a tag. Pasted text only splits when asked to.
        // A pasted list is complete, so its last item becomes a tag too.
        if (!pasted || add_on_paste) && text.contains(|c| delimiters.contains(&c)) {
            let rest = commit(&text, pasted);
            set_field(&rest);
        }
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        // An input method in the middle of a word owns the keys.
        if ev.is_composing() {
            return;
        }
        let Some(field) = input.get() else { return };
        let text = field.value();
        let at_start = field.selection_start().ok().flatten() == Some(0)
            && field.selection_end().ok().flatten() == Some(0);
        let count = tags.with_untracked(Vec::len);
        match ev.key().as_str() {
            "Enter" if !text.trim().is_empty() => {
                ev.prevent_default();
                let rest = commit(&text, true);
                set_field(&rest);
            }
            "Backspace" if at_start && count > 0 => {
                ev.prevent_default();
                match highlighted.get_untracked() {
                    Some(index) => remove(index),
                    None => highlighted.set(Some(count - 1)),
                }
            }
            "Delete" if highlighted.get_untracked().is_some() => {
                ev.prevent_default();
                if let Some(index) = highlighted.get_untracked() {
                    remove(index);
                }
            }
            "ArrowLeft" if at_start && count > 0 => {
                ev.prevent_default();
                let next = highlighted.get_untracked().map_or(count - 1, |n| n.saturating_sub(1));
                highlighted.set(Some(next));
            }
            "ArrowRight" if highlighted.get_untracked().is_some() => {
                ev.prevent_default();
                let next = highlighted.get_untracked().map(|n| n + 1).filter(|&n| n < count);
                highlighted.set(next);
            }
            "Escape" => highlighted.set(None),
            _ => {}
        }
    };
    let on_blur = move |_| {
        highlighted.set(None);
        if add_on_blur {
            if let Some(field) = input.get() {
                let rest = commit(&field.value(), true);
                set_field(&rest);
            }
        }
    };
    let clear = move |_| {
        tags.set(Vec::new());
        highlighted.set(None);
        set_field("");
        changed("Removed all tags".to_string());
        if let Some(field) = input.get() {
            let _ = field.focus();
        }
    };
    let focus_field = move |_| {
        if let Some(field) = input.get() {
            let _ = field.focus();
        }
    };

    let (box_size, input_size, chip_size) = size.classes();
    let chips = move || {
        tags.get()
            .into_iter()
            .enumerate()
            .map(|(index, tag)| {
                let lit = move || highlighted.get() == Some(index);
                view! {
                    <span
                        data-slot="tags-input-item"
                        class=move || {
                            format!(
                                "inline-flex max-w-full shrink-0 items-center gap-1 rounded-lg border bg-muted ps-1.5 pe-0.5 {chip_size} {}",
                                if lit() { "border-ring ring-2 ring-ring/50" } else { "border-border" },
                            )
                        }
                    >
                        <span class="truncate">{tag}</span>
                        <button
                            type="button"
                            tabindex="-1"
                            aria-hidden="true"
                            disabled=disabled
                            class="grid size-5 shrink-0 cursor-pointer place-items-center rounded-[5px] text-muted-foreground hover:bg-foreground/10 hover:text-foreground disabled:hidden [&_svg]:size-3"
                            // Keep focus in the field while pressing.
                            on:mousedown=|ev| ev.prevent_default()
                            on:click=move |_| remove(index)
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
            data-slot="tags-input"
            class=move || {
                format!(
                    "flex w-full min-w-0 cursor-text flex-wrap items-center gap-1 rounded-control border border-border focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:border-input dark:bg-input/30 {box_size} {class} {} {}",
                    if invalid() { "border-destructive! ring-destructive/20 dark:border-destructive/50!" } else { "" },
                    if disabled() { "cursor-not-allowed opacity-60" } else { "" },
                )
            }
            on:click=focus_field
        >
            {chips}
            <input
                node_ref=input
                id=id
                placeholder=move || tags.with(Vec::is_empty).then(|| placeholder.clone())
                maxlength=max_length.map(|n| n.to_string())
                disabled=disabled
                aria-invalid=move || invalid().then_some("true")
                autocomplete="off"
                class=format!(
                    "min-w-20 flex-1 bg-transparent px-1.5 outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed {input_size}",
                )
                on:input=on_input
                on:paste=move |_| pasting.set_value(true)
                on:keydown=on_keydown
                on:blur=on_blur
            />
            <Show when=move || !tags.with(Vec::is_empty) && !disabled()>
                <button
                    type="button"
                    aria-label="Clear all tags"
                    class="ms-auto grid size-6 shrink-0 cursor-pointer place-items-center rounded-md text-muted-foreground outline-none hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 [&_svg]:size-3.5"
                    on:click=clear
                >
                    <Icon d=X />
                </button>
            </Show>
            <span class="sr-only" aria-live="polite">
                {move || announcement.get()}
            </span>
            {name
                .map(|name| {
                    view! {
                        <input
                            type="hidden"
                            name=name
                            prop:value=move || tags.with(|tags| tags.join(", "))
                        />
                    }
                })}
        </div>
    }
}
