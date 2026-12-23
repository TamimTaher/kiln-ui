use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::tags_input::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tags-input",
    group: "Inputs",
    title: "Tags Input",
    icon: crate::icons::NAV_TAG,
    summary: "Type a word, press Enter, and it becomes a removable chip. With paste splitting, a tag limit and validation.",
    intro: "A tags input turns each entry someone types into a chip they can remove, and holds the chips as a list of strings. Enter or a comma adds the typed text as a tag. Reach for it when the values are free text with no fixed list behind them: labels on an issue, skills on a profile, the people on an invite. The chips sit beside a real text field, so a `<label for>` names it and phone keyboards and input methods behave as usual.",
    file: "src/ui/tags_input.rs",
    source: include_str!("../ui/tags_input.rs"),
    depends: &[],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::tags_input::TagsInput;

view! {
    <label for="frameworks">"Frameworks"</label>
    <TagsInput
        id="frameworks"
        default_value=["React", "Solid"]
        placeholder="Add framework"
        on_change=move |tags: Vec<String>| save(tags)
    />
}"#,
    a11y: "The field is a real text input, named by a `<label>` whose `for` matches `id`. Focus stays in it the whole time: Backspace and the arrow keys reach the chips, so the remove buttons on the chips are hidden from screen readers and take no focus. Adding or removing a tag is announced through a polite live region. The clear button at the end is a normal button named Clear all tags. While an input method is composing a word, Enter belongs to it and never adds a half-typed tag.",
    keys: &[
        ("Enter", "Adds the typed text as a tag."),
        (",", "Adds the typed text as a tag, or whichever `delimiters` you set."),
        ("Backspace", "In an empty field, highlights the last tag. Pressed again, removes it."),
        ("Left / Right", "From the start of the field, moves the highlight between tags."),
        ("Delete", "Removes the highlighted tag."),
        ("Escape", "Clears the highlight."),
    ],
    demos: &[
        ("field", "Field", "The box under a label, with a line below that says to press Enter. Unlike the placeholder, which goes away once there are tags, the hint stays on screen while someone types. Use this layout when the tags are one question in a longer form."),
        ("add_on_blur", "Blur behavior", "With `add_on_blur`, text left in the box becomes a tag when focus moves away, so someone who types a framework and tabs to the next field doesn't lose it. Without it, that text stays in the box but isn't part of the value. Turn it on for forms people tab through."),
        ("controlled", "Controlled", "The tags are held in the page's own signal, passed in as `value` and replaced from `on_change` each time one is added or removed. The line below reads the same signal, and Reset writes to it. Hold the list yourself when something besides the field changes it."),
        ("delimiter", "Custom delimiter", "`delimiters` set to a comma and a space, so a space after a word ends the tag just as a comma would. Use it for one-word tags such as hashtags or package names. Keep the default comma when a tag can hold a space, like a city or a full name."),
        ("paste", "Paste behavior", "With `add_on_paste`, pasted text is split on the delimiters into separate tags: try pasting `Vue, Svelte, Astro`. Without it, a paste lands in the field as one piece of text."),
        ("sanitize", "Sanitize value", "`sanitize` rewrites each entry before it is checked. Here it trims and lowercases, so `React` and `react` count as the same tag. Use it to keep a list consistent without asking people to type it exactly."),
        ("validation", "Validation", "`validate` refuses entries shorter than three characters or with anything but letters, digits and hyphens. `on_invalid` shows the reason under the field, marked `invalid`, and the next keystroke clears it. Say what is wrong in words, because a red border doesn't."),
        ("max_tags", "Max tags", "`max` is 3 and two frameworks are already in, so one more is accepted. After that Enter does nothing and the extra text waits in the box. Use a hard cap when the meaning is up to a number, such as three reviewers."),
        ("max_length", "Max length", "`max_length` is 10, so the field stops taking characters at the tenth and cuts a longer paste to fit. The label states the limit up front. It limits each tag; `max` limits how many there are."),
        ("form", "Form", "The tags input sits in a form under the name `labels`, with Save and Reset buttons. Save reads the form's data, where a hidden input holds the tags joined by commas. Reset puts back the tags the field started with: the demo holds the value, since a native reset can't reach the component's state."),
        ("invalid", "Invalid", "`invalid` turns the border to the error color and sets `aria-invalid` on the field. Set it after a failed submit, when the list as a whole breaks a rule, and put the reason in words under the field."),
        ("disabled", "Disabled", "`disabled` dims the box and turns off the field, the remove buttons and the clear button, so the tags can be read but not changed. Use it when a setting is locked, and say why next to the field."),
        ("size", "Size", "`size` takes `Sm`, `Md` (the default) or `Lg`, to sit beside other fields of the same height."),
    ],
    demo_source: include_str!("tags_input.rs"),
    render,
    api: &[(
        "TagsInput",
        &[
            ("value", "Option<Signal<Vec<String>>>", "None", "The tags, when you hold them. Pair it with `on_change`."),
            ("default_value", "Tags", "[]", "The starting tags: an array such as `[\"React\", \"Solid\"]` or a `Vec<String>`."),
            ("on_change", "Option<Callback<Vec<String>>>", "None", "Runs with the whole list after every add or remove."),
            ("placeholder", "String", "\"\"", "Shown while there are no tags."),
            ("id", "Option<String>", "None", "The text field's id, for a `<label for>`."),
            ("name", "Option<String>", "None", "Posts the tags with a form, joined by `\", \"`."),
            ("max", "Option<usize>", "None", "At most this many tags."),
            ("max_length", "Option<usize>", "None", "At most this many characters per tag."),
            ("delimiters", "&'static [char]", "&[',']", "Characters that end a tag as they are typed."),
            ("add_on_paste", "bool", "false", "Split pasted text on the delimiters into several tags."),
            ("add_on_blur", "bool", "false", "Text left in the field becomes a tag when focus leaves."),
            ("sanitize", "Option<Callback<String, String>>", "None", "Rewrites each entry before it is checked."),
            ("validate", "Option<Callback<String, bool>>", "None", "Return `false` to refuse an entry. Repeats are always refused."),
            ("on_invalid", "Option<Callback<String>>", "None", "Runs with a refused entry, then the field empties."),
            ("disabled", "MaybeProp<bool>", "false", "Read-only and dimmed."),
            ("invalid", "MaybeProp<bool>", "false", "Red border and `aria-invalid`."),
            ("size", "TagsInputSize", "TagsInputSize::Md", "`Sm`, `Md` or `Lg`."),
            ("class", "String", "\"\"", "Extra classes for the box, such as a width."),
        ],
    )],
};

demos!(
    hero, field, add_on_blur, controlled, delimiter, paste, sanitize, validation, max_tags,
    max_length, form, invalid, disabled, size,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-hero" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-hero"
                default_value=["React", "Solid", "Vue", "Svelte"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </hero>

// <field>
fn field() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-field" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-field"
                default_value=["React", "Solid"]
                placeholder="Add framework"
            />
            <p class="text-sm text-muted-foreground">"Press Enter to add a tag."</p>
        </div>
    }
}
// </field>

// <add_on_blur>
fn add_on_blur() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-blur" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-blur"
                add_on_blur=true
                default_value=["React"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </add_on_blur>

// <controlled>
fn controlled() -> impl IntoView {
    let (tags, set_tags) = signal(vec!["React".to_string(), "Solid".to_string()]);
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-controlled" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-controlled"
                value=tags
                on_change=move |next| set_tags.set(next)
                placeholder="Add framework"
            />
            <div class="flex items-center justify-between gap-2">
                <p class="text-sm text-muted-foreground">
                    {move || format!("{} tags: {}", tags.get().len(), tags.get().join(", "))}
                </p>
                <Button
                    variant=Variant::Outline
                    size=Size::Sm
                    on:click=move |_| set_tags.set(vec!["React".to_string(), "Solid".to_string()])
                >
                    "Reset"
                </Button>
            </div>
        </div>
    }
}
// </controlled>

// <delimiter>
fn delimiter() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-delimiter" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-delimiter"
                delimiters=&[',', ' ']
                default_value=["React"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </delimiter>

// <paste>
fn paste() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-paste" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput id="tags-paste" add_on_paste=true placeholder="Paste a list" />
        </div>
    }
}
// </paste>

// <sanitize>
fn sanitize() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-sanitize" class="text-sm font-medium">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-sanitize"
                default_value=["react"]
                sanitize=|entry: String| entry.trim().to_lowercase()
                placeholder="Add framework"
            />
        </div>
    }
}
// </sanitize>

// <validation>
fn validation() -> impl IntoView {
    let (error, set_error) = signal(None::<&str>);
    let valid = |entry: String| {
        entry.chars().count() >= 3 && entry.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-validation" class="text-sm font-medium">
                "Min 3 chars, letters, digits and hyphens"
            </label>
            <TagsInput
                id="tags-validation"
                validate=valid
                on_invalid=move |_| set_error.set(Some("Use 3 or more letters, digits or hyphens, once each."))
                invalid=Signal::derive(move || error.get().is_some())
                on:input=move |_| set_error.set(None)
                placeholder="Add framework"
            />
            <Show when=move || error.get().is_some()>
                <p class="text-sm text-destructive">{move || error.get()}</p>
            </Show>
        </div>
    }
}
// </validation>

// <max_tags>
fn max_tags() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-max" class="text-sm font-medium">
                "Frameworks (max 3)"
            </label>
            <TagsInput
                id="tags-max"
                max=3
                default_value=["React", "Solid"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </max_tags>

// <max_length>
fn max_length() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-length" class="text-sm font-medium">
                "Frameworks (max 10 chars)"
            </label>
            <TagsInput
                id="tags-length"
                max_length=10
                default_value=["React"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </max_length>

// <form>
fn form() -> impl IntoView {
    let start = || vec!["bug".to_string(), "frontend".to_string()];
    let (tags, set_tags) = signal(start());
    let (saved, set_saved) = signal(None::<String>);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_saved.set(Some(tags.get().join(", ")));
    };
    let reset = move |_| {
        set_tags.set(start());
        set_saved.set(None);
    };
    view! {
        <form class="flex w-full max-w-sm flex-col gap-3" on:submit=submit on:reset=reset>
            <div class="grid gap-2">
                <label for="tags-form" class="text-sm font-medium">
                    "Labels"
                </label>
                <TagsInput
                    id="tags-form"
                    name="labels"
                    value=tags
                    on_change=move |next| set_tags.set(next)
                    placeholder="Add label"
                />
            </div>
            <div class="flex gap-2">
                <Button size=Size::Sm attr:r#type="submit">
                    "Save"
                </Button>
                <Button variant=Variant::Outline size=Size::Sm attr:r#type="reset">
                    "Reset"
                </Button>
            </div>
            <output class="text-sm text-muted-foreground">
                {move || match saved.get() {
                    Some(labels) => format!("labels: \"{labels}\""),
                    None => "Not saved yet.".to_string(),
                }}
            </output>
        </form>
    }
}
// </form>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-invalid" class="text-sm font-medium text-destructive">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-invalid"
                invalid=true
                default_value=["React"]
                placeholder="Add framework"
            />
            <p class="text-sm text-destructive">"Add at least two frameworks."</p>
        </div>
    }
}
// </invalid>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-disabled" class="text-sm font-medium opacity-60">
                "Frameworks"
            </label>
            <TagsInput
                id="tags-disabled"
                disabled=true
                default_value=["React", "Solid", "Vue"]
                placeholder="Add framework"
            />
        </div>
    }
}
// </disabled>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <label for="tags-sm" class="text-sm font-medium">
                "Small"
            </label>
            <TagsInput id="tags-sm" size=TagsInputSize::Sm default_value=["React", "Solid"] />
            <label for="tags-md" class="mt-2 text-sm font-medium">
                "Medium"
            </label>
            <TagsInput id="tags-md" default_value=["React", "Solid"] />
            <label for="tags-lg" class="mt-2 text-sm font-medium">
                "Large"
            </label>
            <TagsInput id="tags-lg" size=TagsInputSize::Lg default_value=["React", "Solid"] />
        </div>
    }
}
// </size>
