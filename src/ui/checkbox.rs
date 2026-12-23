use super::icon::Icon;
use leptos::prelude::*;

const CHECK: &str = "M20 6 9 17l-5-5";
const MINUS: &str = "M5 12h14";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckboxMotion {
    #[default]
    None,
    Draw,
    Pop,
}

/// A box someone ticks to say yes to one thing. A native checkbox does the
/// work: a form sends `name` with `value` while it is checked, Space
/// toggles it, and a label whose `html_for` is its `id` toggles it too.
#[component]
pub fn Checkbox(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    /// What a form sends while it is checked. `on` when left out.
    #[prop(optional, into)]
    value: Option<String>,
    #[prop(optional)] default_checked: bool,
    /// Whether it is checked, when you keep that. Feed `on_checked_change`
    /// back into it.
    #[prop(optional, into)]
    checked: Option<Signal<bool>>,
    #[prop(optional, into)] on_checked_change: Option<Callback<bool>>,
    /// Shows a dash instead of a tick: some of a group is checked.
    #[prop(optional, into)]
    indeterminate: MaybeProp<bool>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Turns the border red.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Its accessible name where no visible label fits, such as a table row.
    #[prop(optional, into)]
    label: Option<String>,
    /// The id of the visible title when a wrapping label also contains help text.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    /// The id or space-separated ids of hint or error text.
    #[prop(optional, into)]
    described_by: Option<String>,
    /// Opts into a drawn stroke or a spring-like pop for the indicator.
    #[prop(optional)] motion: CheckboxMotion,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let input = NodeRef::<leptos::html::Input>::new();
    if let Some(checked) = checked {
        Effect::new(move |_| {
            let on = checked.get();
            if let Some(input) = input.get() {
                input.set_checked(on);
            }
        });
    }
    Effect::new(move |_| {
        let mixed = indeterminate.get().unwrap_or(false);
        if let Some(input) = input.get() {
            input.set_indeterminate(mixed);
        }
    });
    let start = checked.map_or(default_checked, |checked| checked.get_untracked());
    let fill_motion = if motion != CheckboxMotion::None {
        "motion-safe:checked:bg-transparent motion-safe:dark:checked:bg-transparent"
    } else {
        ""
    };
    let change = move |ev: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&ev);
        if let Some(on_checked_change) = on_checked_change {
            on_checked_change.run(input.checked());
        }
        // The browser toggles checked and clears indeterminate on activation.
        // The caller can keep either controlled value unchanged.
        if let Some(checked) = checked {
            input.set_checked(checked.get_untracked());
        }
        input.set_indeterminate(indeterminate.get_untracked().unwrap_or(false));
    };
    view! {
        <span
            data-slot="checkbox"
            class=format!(
                "relative inline-flex size-4 shrink-0 align-middle \
                 group-has-[>[data-slot=field-content]]/field:mt-px \
                 group-has-[>[data-slot=field-content]>[data-slot=field-label]]/field:-mt-px {class}",
            )
        >
            <input
                node_ref=input
                type="checkbox"
                id=id
                name=name
                value=value
                checked=start
                required=required
                disabled=move || disabled.get().unwrap_or(false)
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                aria-label=label
                aria-labelledby=labelled_by
                aria-describedby=described_by
                class=format!("peer size-4 shrink-0 cursor-pointer appearance-none rounded-[4px] border border-input bg-transparent transition-colors motion-reduce:transition-none
                       checked:border-primary checked:bg-primary dark:bg-input/30 dark:checked:bg-primary
                       focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring
                       disabled:cursor-not-allowed disabled:opacity-50
                       aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20
                       aria-invalid:checked:border-destructive dark:aria-invalid:ring-destructive/40
                       forced-colors:appearance-auto forced-colors:focus-visible:outline-[Highlight] {fill_motion}")
                on:change=change
            />
            {if motion == CheckboxMotion::None {
                view! {
                    <span aria-hidden="true" class="pointer-events-none absolute inset-0 hidden items-center justify-center text-primary-foreground peer-checked:flex peer-indeterminate:hidden peer-disabled:opacity-50 forced-colors:peer-checked:hidden [&_svg]:size-3.5"><Icon d=CHECK /></span>
                    <span aria-hidden="true" class="pointer-events-none absolute inset-0 hidden items-center justify-center text-foreground peer-indeterminate:flex peer-disabled:opacity-50 forced-colors:peer-indeterminate:hidden [&_svg]:size-3.5"><Icon d=MINUS /></span>
                }.into_any()
            } else {
                view! {
                    <span data-slot="checkbox-fill" aria-hidden="true" class="pointer-events-none absolute inset-0 rounded-[4px] bg-primary opacity-0 motion-safe:scale-0 motion-safe:transition-[scale,opacity] motion-safe:duration-200 motion-safe:ease-[cubic-bezier(.2,1.25,.45,1)] motion-safe:peer-checked:scale-100 motion-safe:peer-checked:opacity-100 motion-safe:peer-[:disabled:checked]:opacity-50 motion-reduce:hidden forced-colors:hidden" />
                    <svg data-slot="checkbox-check" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
                        class=match motion {
                            CheckboxMotion::Draw => "pointer-events-none absolute inset-px size-3.5 text-primary-foreground opacity-0 peer-checked:opacity-100 peer-[:disabled:checked]:opacity-50 peer-indeterminate:opacity-0 forced-colors:hidden motion-safe:[stroke-dasharray:1] motion-safe:[stroke-dashoffset:1] motion-safe:transition-[opacity,stroke-dashoffset] motion-safe:duration-240 motion-safe:peer-checked:delay-100 motion-safe:peer-checked:[stroke-dashoffset:0]",
                            _ => "pointer-events-none absolute inset-px size-3.5 text-primary-foreground opacity-0 peer-checked:opacity-100 peer-[:disabled:checked]:opacity-50 peer-indeterminate:opacity-0 forced-colors:hidden motion-safe:scale-50 motion-safe:blur-[2px] motion-safe:transition-[opacity,scale,filter] motion-safe:duration-150 motion-safe:ease-[cubic-bezier(.2,1.4,.5,1)] motion-safe:peer-checked:duration-240 motion-safe:peer-checked:delay-100 motion-safe:peer-checked:scale-100 motion-safe:peer-checked:blur-none",
                        }
                    ><path attr:pathLength="1" d=CHECK /></svg>
                    <svg data-slot="checkbox-mixed-mark" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"
                        class="pointer-events-none absolute inset-px size-3.5 text-foreground opacity-0 peer-indeterminate:opacity-100 forced-colors:hidden motion-safe:duration-200 motion-safe:[stroke-dasharray:1] motion-safe:[stroke-dashoffset:1] motion-safe:transition-[opacity,stroke-dashoffset] motion-safe:peer-indeterminate:[stroke-dashoffset:0]"
                    ><path attr:pathLength="1" d=MINUS /></svg>
                }.into_any()
            }}
        </span>
    }
}
