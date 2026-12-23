use super::class::merge;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone)]
struct GroupCtx {
    name: String,
    start: Option<String>,
    value: Option<Signal<String>>,
    disabled: Signal<bool>,
    animated: bool,
}

/// A set of options where exactly one is picked. Native radio buttons
/// sharing one `name` do the work: picking one clears the others, the
/// group is one tab stop, and the arrow keys move the choice.
#[component]
pub fn RadioGroup(
    /// The form field name. A unique one is made when left out.
    #[prop(optional, into)]
    name: Option<String>,
    /// The value picked at the start, and again after a form reset.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// The picked value, when you keep it.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    #[prop(optional, into)] on_value_change: Option<Callback<String>>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Names the group for screen readers, when no FieldSet legend does.
    #[prop(optional, into)]
    label: Option<String>,
    /// Pops the selection indicator and scales the pressed radio.
    #[prop(optional)] animated: bool,
    /// Classes for the group, a one-column grid by default.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let name = name.unwrap_or_else(|| format!("radio-group-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    provide_context(GroupCtx {
        name,
        start: default_value,
        value,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        animated,
    });
    let change = move |ev: leptos::ev::Event| {
        let picked = event_target::<web_sys::HtmlInputElement>(&ev).value();
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(picked);
        }
    };
    view! {
        <div
            role="radiogroup"
            aria-label=label
            data-slot="radio-group"
            class=merge("grid w-full gap-2", &class)
            on:change=change
        >
            {children()}
        </div>
    }
}

/// One option of a `RadioGroup`: the circle alone. Give it an `id` and put
/// a FieldLabel beside it with `html_for` set to that id.
#[component]
pub fn RadioGroupItem(
    #[prop(into)] value: String,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Draws the circle red.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Its accessible name where no visible label fits.
    #[prop(optional, into)]
    label: Option<String>,
    /// The visible title's id when a wrapping label also contains help.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    /// The id or space-separated ids of hint or error text.
    #[prop(optional, into)]
    described_by: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let group = expect_context::<GroupCtx>();
    let input = NodeRef::<leptos::html::Input>::new();
    let mine = value.clone();
    if let Some(picked) = group.value {
        Effect::new(move |_| {
            let on = picked.get() == mine;
            if let Some(input) = input.get() {
                input.set_checked(on);
            }
        });
    }
    let start = group.value.map(|picked| picked.get_untracked()).or(group.start.clone());
    let checked = start.as_deref() == Some(value.as_str());
    let group_disabled = group.disabled;
    let motion = if group.animated { "motion-safe:transition-transform motion-safe:has-[:active]:scale-[.97]" } else { "" };
    let fill_motion = if group.animated {
        "motion-safe:checked:bg-transparent motion-safe:dark:checked:bg-transparent"
    } else {
        ""
    };
    view! {
        <span
            data-slot="radio-group-item"
            class=format!(
                "relative inline-flex size-4 shrink-0 group-has-[>[data-slot=field-content]]/field:mt-px {motion} {class}",
            )
        >
            <input
                node_ref=input
                type="radio"
                id=id
                name=group.name
                value=value
                checked=checked
                required=required
                disabled=move || disabled.get().unwrap_or(false) || group_disabled.get()
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                aria-label=label
                aria-labelledby=labelled_by
                aria-describedby=described_by
                class=format!("peer size-4 shrink-0 cursor-pointer appearance-none rounded-full border border-input bg-transparent outline-none checked:border-primary checked:bg-primary focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 aria-invalid:checked:border-primary dark:bg-input/30 dark:checked:bg-primary dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 {fill_motion}")
            />
            {group.animated.then(|| view! {
                <span data-slot="radio-group-fill" aria-hidden="true" class="pointer-events-none absolute inset-0 rounded-full bg-primary opacity-0 motion-safe:scale-0 motion-safe:transition-[opacity,scale] motion-safe:duration-200 motion-safe:ease-[cubic-bezier(.2,1.25,.45,1)] motion-safe:peer-checked:scale-100 motion-safe:peer-checked:opacity-100 motion-safe:peer-[:disabled:checked]:opacity-50 motion-reduce:hidden forced-colors:hidden" />
            })}
            <span data-slot="radio-group-indicator" aria-hidden="true" class=if group.animated {
                "pointer-events-none absolute top-1/2 left-1/2 size-2 -translate-1/2 rounded-full bg-primary-foreground opacity-0 peer-checked:opacity-100 peer-[:disabled:checked]:opacity-50 motion-safe:duration-240 motion-safe:scale-0 motion-safe:peer-checked:scale-100 motion-safe:peer-checked:delay-75 motion-safe:transition-[opacity,scale] motion-safe:ease-[cubic-bezier(.2,1.4,.5,1)]"
            } else {
                "pointer-events-none absolute top-1/2 left-1/2 hidden size-2 -translate-1/2 rounded-full bg-primary-foreground peer-checked:block"
            } />
        </span>
    }
}
