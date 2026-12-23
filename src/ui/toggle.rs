use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToggleVariant {
    /// No border; a muted background while pressed.
    #[default]
    Default,
    /// A border at rest.
    Outline,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Md,
    Lg,
}

// Every class is a full literal, so Tailwind's scan finds it. Anything a
// toggle group changes (corners, padding) is kept out of the base, so no two
// classes ever fight over one property.
const BASE: &str = "group/toggle inline-flex shrink-0 items-center justify-center gap-1 whitespace-nowrap \
    text-sm font-medium outline-none transition-all hover:bg-muted hover:text-foreground \
    aria-pressed:bg-muted focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 \
    disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";

impl ToggleVariant {
    pub(super) fn class(self) -> &'static str {
        match self {
            ToggleVariant::Default => "bg-transparent",
            ToggleVariant::Outline => "border border-input bg-transparent",
        }
    }
}

impl ToggleSize {
    /// Height, width, text and icon size.
    pub(super) fn class(self) -> &'static str {
        match self {
            ToggleSize::Sm => "h-7 min-w-7 text-[0.8rem] [&_svg:not([class*='size-'])]:size-3.5",
            ToggleSize::Md => "h-8 min-w-8 [&_svg:not([class*='size-'])]:size-4",
            ToggleSize::Lg => "h-9 min-w-9 [&_svg:not([class*='size-'])]:size-4",
        }
    }

    pub(super) fn radius(self) -> &'static str {
        match self {
            ToggleSize::Sm => "rounded-[8px]",
            _ => "rounded-control",
        }
    }

    /// Side padding, a little less on the side of an `inline-start` or
    /// `inline-end` icon.
    pub(super) fn padding(self) -> &'static str {
        match self {
            ToggleSize::Sm => "px-2.5 has-data-[icon=inline-end]:pe-1.5 has-data-[icon=inline-start]:ps-1.5",
            _ => "px-2.5 has-data-[icon=inline-end]:pe-2 has-data-[icon=inline-start]:ps-2",
        }
    }
}

/// The classes every toggle button has, alone or in a group.
pub(super) fn toggle_base(variant: ToggleVariant, size: ToggleSize) -> String {
    format!("{BASE} {} {}", variant.class(), size.class())
}

/// A button that stays pressed until it is pressed again, such as bold in
/// a toolbar. Style an icon by the state with
/// `group-aria-pressed/toggle:` classes.
#[component]
pub fn Toggle(
    #[prop(optional)] default_pressed: bool,
    /// Whether it is pressed, when you keep that. Feed `on_pressed_change`
    /// back into it.
    #[prop(optional, into)]
    pressed: Option<Signal<bool>>,
    #[prop(optional, into)] on_pressed_change: Option<Callback<bool>>,
    #[prop(optional)] variant: ToggleVariant,
    #[prop(optional)] size: ToggleSize,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Adds a subtle scale while the toggle is pressed.
    #[prop(optional)] animated: bool,
    /// Its accessible name, for an icon-only toggle.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let on = RwSignal::new(pressed.map_or(default_pressed, |pressed| pressed.get_untracked()));
    if let Some(pressed) = pressed {
        Effect::new(move |_| on.set(pressed.get()));
    }
    let motion = if animated { "motion-safe:active:scale-[.97] motion-safe:ease-[cubic-bezier(.2,1.25,.45,1)] motion-reduce:transition-none" } else { "" };
    let press = move |_| {
        let now = !on.get_untracked();
        on.set(now);
        if let Some(on_pressed_change) = on_pressed_change {
            on_pressed_change.run(now);
        }
    };
    view! {
        <button
            type="button"
            data-slot="toggle"
            data-state=move || if on.get() { "on" } else { "off" }
            aria-pressed=move || on.get().to_string()
            aria-label=label
            disabled=move || disabled.get().unwrap_or(false)
            class=format!(
                "{} {} {} {motion} {class}",
                toggle_base(variant, size),
                size.radius(),
                size.padding(),
            )
            on:click=press
        >
            {children()}
        </button>
    }
}
