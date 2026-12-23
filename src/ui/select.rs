use super::icon::Icon;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

const CHEVRON: &str = "M6 9l6 6 6-6";
static NEXT_ANCHOR: AtomicUsize = AtomicUsize::new(0);

#[allow(dead_code)] // The native picker is available to callers that opt into it.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectPicker {
    Native,
    /// Attach the picker to the lower edge of the trigger.
    #[default]
    Edge,
    /// Line up the selected row with the trigger in a short, ungrouped list.
    Selection,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectSize {
    Sm,
    #[default]
    Md,
}

/// How the styled picker reveals the selected option's checkmark.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectCheckAnimation {
    #[default]
    Draw,
    Pop,
}

/// A select with a styled picker where supported and an OS-native fallback.
#[component]
pub fn Select(
    /// Names the control for screen readers.
    #[prop(into)]
    label: String,
    /// Text shown before a choice is made. Uses an empty, non-selectable option.
    #[prop(optional, into)]
    placeholder: Option<String>,
    /// The chosen value, when controlled by application state.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// Runs with the new value whenever the choice changes.
    #[prop(optional, into)]
    on_change: Option<Callback<String>>,
    /// The select's id, for a `<label for>`.
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] invalid: MaybeProp<bool>,
    #[prop(optional, into)] described_by: Option<String>,
    #[prop(optional)] required: bool,
    #[prop(default = Signal::stored(SelectPicker::Edge), into)] picker: Signal<SelectPicker>,
    #[prop(optional)] size: SelectSize,
    /// Animates the styled browser picker and the chosen value.
    #[prop(optional)] animated: bool,
    #[prop(optional)] check_animation: SelectCheckAnimation,
    /// Extra classes for the box, such as `font-mono` or `w-full`.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Select>::new();
    let selected_row = RwSignal::new(None::<(i32, u32)>);
    let anchor = NEXT_ANCHOR.fetch_add(1, Ordering::Relaxed);
    let measure = move || {
        let Some(select) = node.get_untracked() else { return };
        let visible = select.query_selector_all("option:not([hidden])").ok();
        let selected = select.query_selector("option:checked:not([hidden])").ok().flatten();
        let plain = select.query_selector("optgroup, hr").ok().flatten().is_none();
        let alignment = match (visible, selected) {
            (Some(visible), Some(selected)) if plain && visible.length() <= 7 => {
                (0..visible.length())
                    .find(|&row| visible.item(row).as_ref() == Some(selected.as_ref()))
                    .map(|row| (row as i32, visible.length()))
            }
            _ => None,
        };
        selected_row.set(alignment);
    };
    Effect::new(move |_| {
        let value = value.map(|value| value.get());
        let mode = picker.get();
        let Some(select) = node.get() else { return };
        if let Some(value) = value {
            select.set_value(&value);
        }
        if mode == SelectPicker::Selection {
            measure();
        }
    });
    let selection_aligned = move || picker.get() == SelectPicker::Selection && selected_row.get().is_some();
    let height = match size {
        SelectSize::Sm => "h-7",
        SelectSize::Md => "h-8",
    };
    view! {
        <div data-slot="select-wrapper" data-styled-picker=move || (picker.get() != SelectPicker::Native).then_some("")
            class=format!(
                "relative inline-flex {height} shrink-0 items-center rounded-control border border-border has-[select:focus-visible]:z-10 has-[select:focus-visible]:border-ring has-[select:focus-visible]:ring-3 has-[select:focus-visible]:ring-ring/50 has-[select:disabled]:opacity-50 has-[[aria-invalid=true]]:border-destructive dark:border-input dark:bg-input/30 dark:has-[[aria-invalid=true]]:border-destructive/60 {class}",
            )>
            <select
                node_ref=node
                id=id
                name=name
                required=required
                aria-label=label
                aria-describedby=described_by
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                disabled=move || disabled.get().unwrap_or(false)
                data-slot="select"
                data-overlay-motion=move || (animated && picker.get() != SelectPicker::Native && !selection_aligned()).then_some("select")
                data-select-fade=move || (animated && selection_aligned()).then_some("")
                data-select-check=move || (animated && picker.get() != SelectPicker::Native).then_some(match check_animation {
                    SelectCheckAnimation::Draw => "draw",
                    SelectCheckAnimation::Pop => "pop",
                })
                data-align-selection=move || selection_aligned().then_some("")
                style=move || selected_row.get().map(|(row, count)| {
                    format!("--select-anchor: --kiln-select-{anchor}; --selected-row: {row}; --option-count: {count}")
                })
                class="h-full w-full cursor-pointer appearance-none rounded-[inherit] bg-transparent ps-2.5 pe-7 text-sm font-medium outline-none disabled:cursor-not-allowed"
                on:change=move |ev| {
                    let mode = picker.get_untracked();
                    if mode == SelectPicker::Selection {
                        measure();
                    }
                    if animated && mode != SelectPicker::Native {
                        if let Some(select) = node.get_untracked() {
                            let _ = select.remove_attribute("data-overlay-value-enter");
                            let _ = select.offset_width();
                            let _ = select.set_attribute("data-overlay-value-enter", "");
                        }
                    }
                    if let Some(on_change) = on_change {
                        on_change.run(event_target_value(&ev));
                    }
                }
            >
                {placeholder.map(|text| view! { <option value="" disabled hidden selected data-placeholder="">{text}</option> })}
                {children()}
            </select>
            <span aria-hidden="true" data-slot="select-arrow" class="pointer-events-none absolute end-2 text-muted-foreground [&_svg]:size-4">
                <Icon d=CHEVRON />
            </span>
        </div>
    }
}
