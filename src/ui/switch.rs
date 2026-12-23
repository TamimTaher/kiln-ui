use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SwitchSize {
    Sm,
    #[default]
    Default,
}

/// An on and off switch for a setting that applies the moment it flips.
/// A native checkbox with the switch role underneath: a form sends `name`
/// with `value` while it is on, Space and Enter flip it, and a label whose
/// `html_for` is its `id` flips it too.
#[component]
pub fn Switch(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    /// What a form sends while it is on. `on` when left out.
    #[prop(optional, into)]
    value: Option<String>,
    #[prop(optional)] default_checked: bool,
    /// Whether it is on, when you keep that. Feed `on_checked_change` back
    /// into it.
    #[prop(optional, into)]
    checked: Option<Signal<bool>>,
    #[prop(optional, into)] on_checked_change: Option<Callback<bool>>,
    #[prop(optional)] size: SwitchSize,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Gives the track a red outline.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Its accessible name where no visible label fits.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] described_by: Option<String>,
    /// Stretches the thumb toward the middle when pressed and glides to the other edge.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let input = NodeRef::<leptos::html::Input>::new();
    let enter_held = RwSignal::new(false);
    if let Some(checked) = checked {
        Effect::new(move |_| {
            let on = checked.get();
            if let Some(input) = input.get() {
                input.set_checked(on);
            }
        });
    }
    let start = checked.map_or(default_checked, |checked| checked.get_untracked());
    let change = move |ev: leptos::ev::Event| {
        let on = event_target::<web_sys::HtmlInputElement>(&ev).checked();
        if let Some(on_checked_change) = on_checked_change {
            on_checked_change.run(on);
        }
    };
    // A native checkbox ignores Enter; a switch flips on it.
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" {
            ev.prevent_default();
            if !ev.repeat() {
                if animated {
                    enter_held.set(true);
                }
                event_target::<web_sys::HtmlInputElement>(&ev).click();
            }
        }
    };
    let (track, thumb) = match size {
        SwitchSize::Default => (
            "h-[18.4px] w-8",
            "size-4 ltr:peer-checked:translate-x-[calc(100%-2px)] rtl:peer-checked:-translate-x-[calc(100%-2px)]",
        ),
        SwitchSize::Sm => (
            "h-3.5 w-6",
            "size-3 ltr:peer-checked:translate-x-[calc(100%-2px)] rtl:peer-checked:-translate-x-[calc(100%-2px)]",
        ),
    };
    let size_name = if size == SwitchSize::Sm { "sm" } else { "default" };
    let thumb = if animated {
        match size {
            SwitchSize::Sm => "start-px h-3 w-(--thumb-width) [--thumb-width:12px] peer-checked:start-[calc(100%-var(--thumb-width)-1px)] motion-safe:peer-active:[--thumb-width:14px] motion-safe:data-[enter-held]:[--thumb-width:14px]",
            SwitchSize::Default => "start-px h-4 w-(--thumb-width) [--thumb-width:16px] peer-checked:start-[calc(100%-var(--thumb-width)-1px)] motion-safe:peer-active:[--thumb-width:19px] motion-safe:data-[enter-held]:[--thumb-width:19px]",
        }
    } else { thumb };
    let thumb_motion = if animated { "motion-safe:transition-[inset-inline-start,width] motion-safe:duration-260 motion-safe:ease-[cubic-bezier(.2,1.25,.45,1)]" } else { "start-px transition-transform" };
    let track_motion = if animated { "" } else { "transition-all" };
    view! {
        <span
            data-slot="switch"
            data-size=size_name
            class=format!("relative inline-flex shrink-0 items-center {class}")
        >
            <input
                node_ref=input
                type="checkbox"
                role="switch"
                id=id
                name=name
                value=value
                checked=start
                required=required
                disabled=move || disabled.get().unwrap_or(false)
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                aria-label=label
                aria-describedby=described_by
                class=format!(
                    "peer {track} shrink-0 cursor-pointer appearance-none rounded-full border border-transparent bg-input outline-none {track_motion} checked:bg-primary focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-input/80 dark:checked:bg-primary dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40",
                )
                on:change=change
                on:keydown=key
                on:keyup=move |ev: leptos::ev::KeyboardEvent| {
                    if animated && ev.key() == "Enter" { enter_held.set(false); }
                }
                on:blur=move |_| { if animated { enter_held.set(false); } }
            />
            <span
                data-slot="switch-thumb"
                data-enter-held=move || (animated && enter_held.get()).then_some("")
                class=format!(
                    "pointer-events-none absolute top-1/2 block -translate-y-1/2 rounded-full bg-background ring-0 peer-disabled:opacity-50 dark:bg-foreground dark:peer-checked:bg-primary-foreground {thumb_motion} {thumb}",
                )
            />
        </span>
    }
}
