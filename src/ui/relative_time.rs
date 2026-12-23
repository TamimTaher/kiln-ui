use leptos::prelude::*;
use std::time::Duration;
use web_sys::js_sys::{Array, Date, Intl, Object, Reflect};

/// Intl.DateTimeFormat options, as (name, value) pairs, such as
/// `("month", "long")`. Use `("hourCycle", "h23")` for a 24-hour clock.
pub type FormatOptions = &'static [(&'static str, &'static str)];

const DATE: FormatOptions = &[("year", "numeric"), ("month", "long"), ("day", "numeric")];
const TIME: FormatOptions = &[("hour", "2-digit"), ("minute", "2-digit"), ("second", "2-digit")];

#[derive(Clone, Copy)]
struct ClockCtx {
    /// Milliseconds since the epoch.
    now: Signal<f64>,
    locale: &'static str,
    date: FormatOptions,
    time: FormatOptions,
}

#[derive(Clone)]
struct ZoneCtx(&'static str);

/// `at` written by Intl for `zone`, with `options`.
fn write(at: f64, zone: &str, locale: &str, options: FormatOptions) -> String {
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"timeZone".into(), &zone.into());
    for (name, value) in options {
        let _ = Reflect::set(&opts, &(*name).into(), &(*value).into());
    }
    let format = Intl::DateTimeFormat::new(&Array::of1(&locale.into()), &opts).format();
    format.call1(&format, &Date::new(&at.into())).ok().and_then(|text| text.as_string()).unwrap_or_default()
}

/// A world clock: one row per time zone, all reading one timer so they turn
/// over on the same second. Give it a `value` to show one fixed moment
/// everywhere instead.
#[component]
pub fn RelativeTime(
    /// A fixed moment, in milliseconds since the epoch. Live when left out.
    #[prop(optional, into)]
    value: Option<Signal<f64>>,
    #[prop(default = "en-US")] locale: &'static str,
    #[prop(default = DATE)] date_options: FormatOptions,
    #[prop(default = TIME)] time_options: FormatOptions,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let now = match value {
        Some(value) => value,
        None => {
            let tick = RwSignal::new(Date::now());
            if let Ok(timer) = set_interval_with_handle(move || tick.set(Date::now()), Duration::from_secs(1)) {
                on_cleanup(move || timer.clear());
            }
            tick.into()
        }
    };
    provide_context(ClockCtx { now, locale, date: date_options, time: time_options });
    view! {
        <div data-slot="relative-time" class=format!("grid gap-2 text-sm {class}")>
            {children()}
        </div>
    }
}

/// One row, for an IANA time zone such as `Europe/Paris`.
#[component]
pub fn RelativeTimeZone(zone: &'static str, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    provide_context(ZoneCtx(zone));
    view! {
        <div data-slot="relative-time-zone" class=format!("flex min-w-0 items-center justify-between gap-4 text-xs {class}")>
            {children()}
        </div>
    }
}

/// A short code for the zone, such as PAR.
#[component]
pub fn RelativeTimeZoneLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            data-slot="relative-time-zone-label"
            class=format!(
                "inline-flex h-5 shrink-0 items-center justify-center rounded-sm bg-secondary px-1.5 font-mono text-[0.6875rem] font-medium text-secondary-foreground {class}",
            )
        >
            {children()}
        </span>
    }
}

/// The date in the row's zone.
#[component]
pub fn RelativeTimeZoneDate(#[prop(optional, into)] class: String) -> impl IntoView {
    let clock = expect_context::<ClockCtx>();
    let ZoneCtx(zone) = expect_context::<ZoneCtx>();
    view! {
        <span data-slot="relative-time-zone-date" class=format!("truncate {class}")>
            {move || write(clock.now.get(), zone, clock.locale, clock.date)}
        </span>
    }
}

/// The time in the row's zone, as a `<time>` holding the instant.
#[component]
pub fn RelativeTimeZoneDisplay(#[prop(optional, into)] class: String) -> impl IntoView {
    let clock = expect_context::<ClockCtx>();
    let ZoneCtx(zone) = expect_context::<ZoneCtx>();
    let iso = move || Date::new(&clock.now.get().into()).to_iso_string().as_string().unwrap_or_default();
    view! {
        <time datetime=iso data-slot="relative-time-zone-display" class=format!("shrink-0 tabular-nums text-muted-foreground {class}")>
            {move || write(clock.now.get(), zone, clock.locale, clock.time)}
        </time>
    }
}
