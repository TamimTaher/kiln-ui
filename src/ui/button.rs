use leptos::either::Either;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

// A library enum: an app is not expected to use every size.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    IconXs,
    IconSm,
    Icon,
    IconLg,
    IconXl,
}

// Tailwind finds classes by scanning this file as plain text, so every class
// name must appear here as a complete literal. There is no class merging:
// anything that differs per variant or size (border color, radius, text and
// icon size, focus ring color) is left out of BASE and set exactly once.
const BASE: &str = "group/button relative inline-flex shrink-0 select-none items-center \
    justify-center whitespace-nowrap border bg-clip-padding font-medium outline-none \
    transition-transform focus-visible:ring-3 active:not-aria-[haspopup]:translate-y-px \
    active:not-aria-[haspopup]:scale-[0.98] disabled:pointer-events-none disabled:opacity-50 \
    [&_svg]:pointer-events-none [&_svg]:shrink-0";

const FOCUS: &str = "focus-visible:border-ring focus-visible:ring-ring/50";

impl Variant {
    fn class(self) -> &'static str {
        match self {
            Variant::Default => {
                "border-transparent bg-primary text-primary-foreground hover:bg-primary/80"
            }
            Variant::Outline => {
                "border-border bg-background hover:bg-muted hover:text-foreground \
                 aria-expanded:bg-muted aria-expanded:text-foreground dark:border-input \
                 dark:bg-input/30 dark:hover:bg-input/50"
            }
            Variant::Secondary => {
                "border-transparent bg-secondary text-secondary-foreground \
                 hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)] \
                 aria-expanded:bg-secondary aria-expanded:text-secondary-foreground"
            }
            Variant::Ghost => {
                "border-transparent hover:bg-muted hover:text-foreground aria-expanded:bg-muted \
                 aria-expanded:text-foreground dark:hover:bg-muted/50"
            }
            Variant::Destructive => {
                "border-transparent bg-destructive/10 text-destructive hover:bg-destructive/20 \
                 dark:bg-destructive/20 dark:hover:bg-destructive/30"
            }
            Variant::Link => "border-transparent text-primary underline-offset-4 hover:underline",
        }
    }

    fn focus(self) -> &'static str {
        match self {
            Variant::Destructive => {
                "focus-visible:border-destructive/40 focus-visible:ring-destructive/20 \
                 dark:focus-visible:ring-destructive/40"
            }
            _ => FOCUS,
        }
    }
}

impl Size {
    // An icon marked `attr:data-icon="inline-start"` or `"inline-end"` trims
    // the padding on its side, so the button looks balanced.
    fn class(self) -> &'static str {
        match self {
            Size::Xs => {
                "h-6 gap-1 px-2 text-xs has-data-[icon=inline-end]:pe-1.5 \
                 has-data-[icon=inline-start]:ps-1.5 [&_svg:not([class*='size-'])]:size-3"
            }
            Size::Sm => {
                "h-7 gap-1 px-2.5 text-[0.8rem] leading-[calc(1.25/0.875)] \
                 has-data-[icon=inline-end]:pe-1.5 \
                 has-data-[icon=inline-start]:ps-1.5 [&_svg:not([class*='size-'])]:size-3.5"
            }
            Size::Md => {
                "h-8 gap-1.5 px-2.5 text-sm has-data-[icon=inline-end]:pe-2 \
                 has-data-[icon=inline-start]:ps-2 [&_svg:not([class*='size-'])]:size-4"
            }
            Size::Lg => {
                "h-9 gap-1.5 px-2.5 text-sm has-data-[icon=inline-end]:pe-2 \
                 has-data-[icon=inline-start]:ps-2 [&_svg:not([class*='size-'])]:size-4"
            }
            Size::Xl => {
                "h-10 gap-1.5 px-4 text-base has-data-[icon=inline-end]:pe-2 \
                 has-data-[icon=inline-start]:ps-2 [&_svg:not([class*='size-'])]:size-4"
            }
            Size::IconXs => "size-6 text-xs [&_svg:not([class*='size-'])]:size-3",
            Size::IconSm => "size-7 text-sm [&_svg:not([class*='size-'])]:size-4",
            Size::Icon => "size-8 text-sm [&_svg:not([class*='size-'])]:size-4",
            Size::IconLg => "size-9 text-sm [&_svg:not([class*='size-'])]:size-4",
            Size::IconXl => "size-10 text-sm [&_svg:not([class*='size-'])]:size-5",
        }
    }

    // The small sizes get a slightly tighter corner.
    fn radius(self) -> &'static str {
        match self {
            Size::Xs | Size::Sm | Size::IconXs | Size::IconSm => "rounded-lg",
            _ => "rounded-control",
        }
    }
}

/// A native `<button type="button">`, or an `<a>` when `href` is set.
///
/// `on:*` handlers and `attr:*` attributes written on `<Button>` land on
/// the root element, so `on:click` and `attr:aria-label` just work.
#[component]
pub fn Button(
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    /// Blocks presses and dims the button.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Swaps the label for a spinner without changing the button's width.
    #[prop(optional, into)]
    loading: MaybeProp<bool>,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    /// Gives the press and release a spring-like response.
    #[prop(optional)]
    press_motion: bool,
    /// Render a link that looks like a button.
    #[prop(optional, into)]
    href: Option<String>,
    // ponytail: classes are appended, not merged. A utility here that sets the
    // same CSS property as a built-in one will not reliably win. Add the
    // `tailwind_fuse` crate if overrides become a real need.
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let radius = if pill { "rounded-full" } else { size.radius() };
    let motion = if press_motion {
        "duration-250 ease-[cubic-bezier(.23,1.4,.32,1)] active:not-aria-[haspopup]:scale-[.97]! active:not-aria-[haspopup]:translate-y-0! active:duration-100 motion-reduce:transition-none motion-reduce:active:not-aria-[haspopup]:scale-100!"
    } else {
        ""
    };
    let class = format!(
        "{BASE} {radius} {} {} {} {motion} {class}",
        variant.class(),
        variant.focus(),
        size.class()
    );
    let loading = move || loading.get().unwrap_or(false);
    let blocked = move || disabled.get().unwrap_or(false) || loading();

    // While loading, the label keeps its place (so the width never jumps) and
    // stays readable to screen readers. It is only made see-through. Plain
    // text uses a block so its visible letters can be centered by text-box.
    let content = view! {
        <span
            class="inline-flex items-center justify-center gap-[inherit] [&:not(:has(*))]:block [&:not(:has(*))]:[text-box:trim-both_cap_alphabetic]"
            class:opacity-0=loading
        >
            {children()}
        </span>
        <Show when=loading>
            <span class="absolute inset-0 flex items-center justify-center">
                <Spinner />
            </span>
        </Show>
    };

    match href {
        Some(href) => Either::Left(view! {
            <a
                href=move || (!blocked()).then(|| href.clone())
                class=format!("{class} aria-disabled:pointer-events-none aria-disabled:opacity-50")
                role=move || blocked().then_some("link")
                aria-disabled=move || blocked().then_some("true")
                aria-busy=move || loading().then_some("true")
                data-state=move || if loading() { "loading" } else { "idle" }
                on:click:capture=move |event| {
                    if blocked() {
                        event.prevent_default();
                        event.stop_immediate_propagation();
                    }
                }
            >
                {content}
            </a>
        }),
        None => Either::Right(view! {
            <button
                type="button"
                class=class
                disabled=blocked
                aria-busy=move || loading().then_some("true")
                data-state=move || if loading() { "loading" } else { "idle" }
            >
                {content}
            </button>
        }),
    }
}

/// Wraps a text label that sits next to an icon or spinner in a [`Button`].
/// Plain text on its own is centered automatically.
#[component]
pub fn ButtonLabel(children: Children) -> impl IntoView {
    view! { <span class="[text-box:trim-both_cap_alphabetic]">{children()}</span> }
}

#[component]
pub fn Spinner() -> impl IntoView {
    view! {
        <svg
            class="size-4 animate-spin"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            aria-hidden="true"
        >
            <path d="M21 12a9 9 0 1 1-6.2-8.6" />
        </svg>
    }
}
