//! File sizes, numbers, currency, percents and relative times, written by
//! the browser's Intl API in the reader's own locale.

use leptos::prelude::*;
use web_sys::js_sys::{Array, Date, Intl, Object, Reflect};

/// Options for Intl, set key by key.
fn options(pairs: &[(&str, Option<leptos::wasm_bindgen::JsValue>)]) -> Object {
    let o = Object::new();
    for (key, value) in pairs {
        if let Some(value) = value {
            let _ = Reflect::set(&o, &(*key).into(), value);
        }
    }
    o
}

fn number(value: f64, opts: &Object) -> String {
    let format = Intl::NumberFormat::new(&Array::new(), opts).format();
    format.call1(&leptos::wasm_bindgen::JsValue::UNDEFINED, &value.into()).ok().and_then(|s| s.as_string()).unwrap_or_else(|| value.to_string())
}

const BYTE_UNITS: [&str; 5] = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"];

/// How a unit is written.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum UnitDisplay {
    /// "1.5 megabytes"
    Long,
    /// "1.5 MB"
    #[default]
    Short,
    /// "1.5MB"
    Narrow,
}

impl UnitDisplay {
    fn name(self) -> &'static str {
        match self {
            UnitDisplay::Long => "long",
            UnitDisplay::Short => "short",
            UnitDisplay::Narrow => "narrow",
        }
    }
}

/// The steps between units: 1000, or 1024. Intl has no binary units
/// (kibibyte), so Binary changes the base and keeps the names.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum UnitSystem {
    #[default]
    Decimal,
    Binary,
}

/// `value` bytes in the largest unit under 1000 (or 1024) of them.
pub fn format_bytes(value: f64, display: UnitDisplay, system: UnitSystem) -> String {
    let base = if system == UnitSystem::Binary { 1024.0 } else { 1000.0 };
    let (mut next, mut index) = (value, 0);
    while next >= base && index < BYTE_UNITS.len() - 1 {
        next /= base;
        index += 1;
    }
    number(
        next,
        &options(&[
            ("maximumFractionDigits", Some((if index == 0 { 0 } else { 1 }).into())),
            ("style", Some("unit".into())),
            ("unit", Some(BYTE_UNITS[index].into())),
            ("unitDisplay", Some(display.name().into())),
        ]),
    )
}

/// A file size, such as 120 kB.
#[component]
pub fn FormatByte(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] unit_display: UnitDisplay,
    #[prop(optional)] unit_system: UnitSystem,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! { <span class=class data-slot="format-byte">{move || format_bytes(value.get(), unit_display, unit_system)}</span> }
}

/// A number with any Intl.NumberFormat options you set.
#[component]
pub fn FormatNumber(
    #[prop(into)] value: Signal<f64>,
    /// "decimal", "currency", "percent" or "unit".
    #[prop(optional, into)]
    style: Option<&'static str>,
    /// A currency code, such as "USD", with style "currency".
    #[prop(optional, into)]
    currency: Option<&'static str>,
    /// "standard" or "compact" (1.2M).
    #[prop(optional, into)]
    notation: Option<&'static str>,
    #[prop(optional, into)] minimum_fraction_digits: Option<u8>,
    #[prop(optional, into)] maximum_fraction_digits: Option<u8>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let opts = move || {
        options(&[
            ("style", style.map(Into::into)),
            ("currency", currency.map(Into::into)),
            ("notation", notation.map(Into::into)),
            ("minimumFractionDigits", minimum_fraction_digits.map(Into::into)),
            ("maximumFractionDigits", maximum_fraction_digits.map(Into::into)),
        ])
    };
    view! { <span class=class data-slot="format-number">{move || number(value.get(), &opts())}</span> }
}

/// How a relative time's unit is written.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum RelativeStyle {
    /// "3 months ago"
    #[default]
    Long,
    /// "3 mo. ago"
    Short,
    Narrow,
}

/// The unit that reads best for `seconds` from now, and how many of it.
fn relative_unit(seconds: f64) -> (&'static str, f64) {
    let abs = seconds.abs();
    match abs {
        a if a < 60.0 => ("second", seconds.round()),
        a if a < 3600.0 => ("minute", (seconds / 60.0).round()),
        a if a < 86_400.0 => ("hour", (seconds / 3600.0).round()),
        a if a < 2_592_000.0 => ("day", (seconds / 86_400.0).round()),
        a if a < 31_536_000.0 => ("month", (seconds / 2_592_000.0).round()),
        _ => ("year", (seconds / 31_536_000.0).round()),
    }
}

/// How long ago, or how far ahead, a moment is: "3 months ago", "tomorrow".
/// It's worked out once, when it renders.
#[component]
pub fn FormatRelativeTime(
    /// The moment, in milliseconds since 1970 (Date::now()-style).
    #[prop(into)]
    value: Signal<f64>,
    #[prop(optional)] style: RelativeStyle,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let text = move || {
        let (unit, amount) = relative_unit((value.get() - Date::now()) / 1000.0);
        let style = match style {
            RelativeStyle::Long => "long",
            RelativeStyle::Short => "short",
            RelativeStyle::Narrow => "narrow",
        };
        let opts = options(&[("numeric", Some("auto".into())), ("style", Some(style.into()))]);
        Intl::RelativeTimeFormat::new(&Array::new(), &opts).format(amount, unit).as_string().unwrap_or_default()
    };
    view! { <span class=class data-slot="format-relative-time">{text}</span> }
}

#[cfg(test)]
mod tests {
    use super::relative_unit;

    #[test]
    fn picks_the_unit_that_reads_best() {
        assert_eq!(relative_unit(-90.0), ("minute", -2.0));
        assert_eq!(relative_unit(-3.0 * 86_400.0), ("day", -3.0));
        assert_eq!(relative_unit(-400.0 * 86_400.0), ("year", -1.0));
    }
}
