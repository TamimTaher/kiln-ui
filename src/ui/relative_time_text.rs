//! A moment said the way people say it, and kept true as time passes. The
//! unit comes from how far away the moment is; the phrase is written by
//! the browser's Intl.RelativeTimeFormat; a timer checks the clock again
//! every few seconds. The exact time is in `datetime` and the tooltip.

use super::text_fx::every;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{global, Array, Date, Function, Object, Reflect};

/// The unit a span of seconds is best said in, and how many of it,
/// negative for the past: -90 is (-2, "minute").
pub fn relative(seconds: f64) -> (i64, &'static str) {
    const UNITS: [(f64, &str); 6] = [(31_557_600.0, "year"), (2_629_800.0, "month"), (604_800.0, "week"), (86_400.0, "day"), (3600.0, "hour"), (60.0, "minute")];
    for (size, unit) in UNITS {
        if seconds.abs() >= size {
            return ((seconds / size).round() as i64, unit);
        }
    }
    (seconds.round() as i64, "second")
}

/// The phrase for `count` of `unit` in `locale`, or plain English when the
/// browser has no formatter for it.
fn phrase(count: i64, unit: &str, locale: &str) -> String {
    let said = || -> Result<String, JsValue> {
        let options = Object::new();
        Reflect::set(&options, &"numeric".into(), &"auto".into())?;
        let constructor: Function = Reflect::get(&Reflect::get(&global(), &"Intl".into())?, &"RelativeTimeFormat".into())?.unchecked_into();
        let formatter = Reflect::construct(&constructor, &Array::of2(&locale.into(), &options))?;
        let format: Function = Reflect::get(&formatter, &"format".into())?.unchecked_into();
        format.call2(&formatter, &(count as f64).into(), &unit.into())?.as_string().ok_or(JsValue::NULL)
    };
    said().unwrap_or_else(|_| if count < 0 { format!("{} {unit}s ago", -count) } else { format!("in {count} {unit}s") })
}

#[component]
pub fn RelativeTimeText(
    /// The moment, in milliseconds since 1970.
    time: f64,
    /// The language the phrase is written in.
    #[prop(default = "en".to_string(), into)]
    locale: String,
    /// How often it checks the clock, in seconds.
    #[prop(default = 10)]
    refresh: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let now = RwSignal::new(Date::now());
    every(refresh.max(1) * 1000, move || now.set(Date::now()));
    // An invalid date has no ISO form: asking for one would throw.
    let (exact, full) = if time.is_finite() {
        let date = Date::new(&time.into());
        (String::from(date.to_iso_string()), String::from(date.to_locale_string(&locale, &JsValue::UNDEFINED)))
    } else {
        Default::default()
    };
    let said = Memo::new(move |_| {
        let (count, unit) = relative((time - now.get()) / 1000.0);
        phrase(count, unit, &locale)
    });
    view! {
        <time class=class data-slot="relative-time-text" datetime=exact title=full>
            {move || said.get()}
        </time>
    }
}

#[cfg(test)]
mod tests {
    use super::relative;

    #[test]
    fn the_unit_follows_the_distance() {
        assert_eq!(relative(-30.0), (-30, "second"));
        assert_eq!(relative(-90.0), (-2, "minute"));
        assert_eq!(relative(3.0 * 86_400.0), (3, "day"));
        assert_eq!(relative(-400.0 * 86_400.0), (-1, "year"));
    }
}
