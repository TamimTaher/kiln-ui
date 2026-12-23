use super::icon::Icon;
use leptos::prelude::*;

const CHEVRON: &str = "M6 9l6 6 6-6";

// A library enum: an app is not expected to use every size.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq)]
pub enum NativeSelectSize {
    Sm,
    #[default]
    Md,
}

/// The browser's own `<select>`, with the border, height and focus ring of
/// an Input. The open list is the one the browser or the phone draws, so it
/// scrolls, jumps to typed letters and works with no script.
#[component]
pub fn NativeSelect(
    /// For a label's `html_for`.
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    /// The chosen value, when you keep it.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// Runs with the new value whenever the choice changes.
    #[prop(optional, into)]
    on_change: Option<Callback<String>>,
    #[prop(optional)] size: NativeSelectSize,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// A red border and ring.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Its accessible name where no visible label points at it.
    #[prop(optional, into)]
    label: Option<String>,
    /// The id of a hint that describes it, such as a FieldDescription's.
    #[prop(optional, into)]
    described_by: Option<String>,
    /// Classes for the wrapper. Replaces the default width, `w-fit`.
    #[prop(into, default = "w-fit".to_string())]
    class: String,
    children: Children,
) -> impl IntoView {
    let select = NodeRef::<leptos::html::Select>::new();
    if let Some(value) = value {
        // After the options exist, so the value has something to match.
        Effect::new(move |_| {
            let value = value.get();
            if let Some(select) = select.get() {
                select.set_value(&value);
            }
        });
    }
    let (size_name, shape) = match size {
        NativeSelectSize::Sm => ("sm", "h-7 rounded-[8px] py-0.5"),
        NativeSelectSize::Md => ("default", "h-8 rounded-control py-1"),
    };
    view! {
        <div
            data-slot="native-select-wrapper"
            data-size=size_name
            class=format!("group/native-select relative has-[select:disabled]:opacity-50 {class}")
        >
            <select
                id=id
                name=name
                required=required
                aria-label=label
                aria-describedby=described_by
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                disabled=move || disabled.get().unwrap_or(false)
                node_ref=select
                data-slot="native-select"
                data-size=size_name
                class=format!(
                    "{shape} w-full min-w-0 cursor-pointer select-none appearance-none border border-input bg-transparent pe-8 ps-2.5 text-sm outline-none transition-colors focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-input/30 dark:hover:bg-input/50 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40",
                )
                on:change=move |ev| {
                    if let Some(on_change) = on_change {
                        on_change.run(event_target_value(&ev));
                    }
                }
            >
                {children()}
            </select>
            <span
                aria-hidden="true"
                data-slot="native-select-icon"
                class="pointer-events-none absolute end-2.5 top-1/2 -translate-y-1/2 select-none text-muted-foreground [&_svg]:size-4"
            >
                <Icon d=CHEVRON />
            </span>
        </div>
    }
}

/// One choice in a `NativeSelect`. An empty `value` makes a prompt that
/// shows until something else is picked.
#[component]
pub fn NativeSelectOption(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    // The open list is drawn by the browser, in the system's colors.
    view! {
        <option
            value=value
            disabled=move || disabled.get().unwrap_or(false)
            data-slot="native-select-option"
            class="bg-[Canvas] text-[CanvasText]"
        >
            {children()}
        </option>
    }
}

/// A labeled group of options. The browser draws the label as a heading in
/// the open list, and it can't be picked.
#[component]
pub fn NativeSelectOptGroup(#[prop(into)] label: String, children: Children) -> impl IntoView {
    view! {
        <optgroup label=label data-slot="native-select-optgroup" class="bg-[Canvas] text-[CanvasText]">
            {children()}
        </optgroup>
    }
}
