//! A link to a GitHub repository that shows its star count, counted up
//! from zero when it arrives. The count comes from GitHub's public API,
//! asked once from the visitor's browser, unless you pass `stars`
//! yourself. A failed request leaves a dash and the link still works.
//! With reduced motion the number is just set.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use super::sliding_number::SlidingNumber;
use crate::icons::STAR;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

/// 987, 1.2k, 21.4k, 3.1M.
pub fn compact(n: u32) -> String {
    let short = |value: f64, unit: &str| {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.strip_suffix(".0").unwrap_or(&text))
    };
    match n {
        0..=999 => n.to_string(),
        1_000..=999_949 => short(n as f64 / 1_000.0, "k"),
        _ => short(n as f64 / 1_000_000.0, "M"),
    }
}

async fn fetch_stars(repo: &str) -> Option<u32> {
    use web_sys::js_sys::Reflect;
    let response = JsFuture::from(window().fetch_with_str(&format!("https://api.github.com/repos/{repo}"))).await.ok()?;
    let response = response.dyn_into::<web_sys::Response>().ok()?;
    if !response.ok() {
        return None;
    }
    let body = JsFuture::from(response.json().ok()?).await.ok()?;
    Reflect::get(&body, &"stargazers_count".into()).ok()?.as_f64().map(|n| n as u32)
}

/// How many steps the count takes to reach the total, 20ms apart.
const STEPS: u32 = 45;
const BURST: &str = "@keyframes star-count-burst{0%{opacity:0;scale:0}20%{opacity:1;scale:1}100%{opacity:0;scale:0;translate:var(--star-x) var(--star-y)}}";

#[component]
pub fn GithubStarsButton(
    /// The repository, as `owner/name`.
    #[prop(into)]
    repo: String,
    /// A count you already have. Skips the request to GitHub.
    #[prop(optional, into)]
    stars: Option<u32>,
    /// Counts up from zero when the number arrives.
    #[prop(default = true)]
    count_up: bool,
    /// Rolls the digits, fills the star, and celebrates when the count lands.
    #[prop(optional)] animated: bool,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label before the count. "Star" by default.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let total = RwSignal::new(stars);
    let shown = RwSignal::new(None::<u32>);
    let pending = RwSignal::new(stars.is_none());
    let motion = RwSignal::new(false);
    if stars.is_none() {
        let repo = repo.clone();
        spawn_local(async move {
            if let Some(n) = fetch_stars(&repo).await {
                let _ = total.try_set(Some(n));
            }
            let _ = pending.try_set(false);
        });
    }
    Effect::new(move |_| {
        let Some(n) = total.get() else { return };
        let still = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
        if !count_up || still {
            shown.set(Some(n));
            return;
        }
        if animated {
            motion.set(true);
            shown.set(Some(0));
        }
        let step = StoredValue::new(0u32);
        let timer = StoredValue::new(None::<IntervalHandle>);
        let tick = move || {
            let i = (step.get_value() + 1).min(STEPS);
            step.set_value(i);
            // Fast at first, slowing into the total.
            let eased = 1.0 - (1.0 - i as f64 / STEPS as f64).powi(3);
            let _ = shown.try_set(Some((n as f64 * eased).round() as u32));
            if i == STEPS {
                if let Some(t) = timer.get_value() {
                    t.clear();
                }
            }
        };
        timer.set_value(set_interval_with_handle(tick, Duration::from_millis(20)).ok());
        on_cleanup(move || {
            if let Some(t) = timer.try_get_value().flatten() {
                t.clear();
            }
        });
    });
    let fill = move || match (shown.get(), total.get()) {
        (Some(count), Some(target)) if target > 0 => f64::from(count) * 100.0 / f64::from(target),
        (Some(_), _) => 100.0,
        _ => 0.0,
    };
    view! {
        <Button attr:rel="noreferrer" attr:target="_blank" attr:aria-busy=move || (animated && pending.get()).then_some("true")
            class=format!("aria-busy:invisible {class}") href=format!("https://github.com/{repo}") size=size variant=variant press_motion=animated>
            <span aria-hidden="true" class="relative grid place-items-center transition-colors duration-200 group-hover/button:text-amber-500 group-hover/button:[&_svg]:fill-current">
                <Icon d=STAR />
                {animated.then(|| view! {
                    <style>{BURST}</style>
                    <span class="absolute inset-0 text-amber-500 [&_svg]:fill-current" data-slot="star-count-fill"
                        style:clip-path=move || format!("inset({}% 0 0)", 100.0 - fill())><Icon d=STAR /></span>
                    <span class="group/star absolute inset-0 pointer-events-none" data-slot="star-count-burst"
                        data-landed=move || (motion.get() && shown.get().is_some() && shown.get() == total.get()).then_some("")>
                        {[(0, -18), (16, -9), (16, 9), (0, 18), (-16, 9), (-16, -9)].map(|(x, y)| view! {
                            <span class="absolute inset-0 m-auto size-1 rounded-full bg-amber-500 opacity-0 motion-safe:group-data-[landed]/star:animate-[star-count-burst_600ms_ease-out]"
                                style=format!("--star-x:{x}px;--star-y:{y}px")></span>
                        }).collect_view()}
                    </span>
                })}
            </span>
            {match children {
                Some(children) => children().into_any(),
                None => "Star".into_any(),
            }}
            <span class="sr-only">{format!(" {repo} on GitHub.")}</span>
            <span class="ms-0.5 border-s border-current/20 ps-2 tabular-nums" data-slot="github-stars-button-count">
                {move || if animated && total.get().is_some() {
                    let target = total.get().unwrap_or_default();
                    let (scale, suffix) = match target {
                        0..=999 => (1.0, ""),
                        1_000..=999_949 => (1_000.0, "k"),
                        _ => (1_000_000.0, "M"),
                    };
                    let value = Signal::derive(move || f64::from(shown.get().unwrap_or_default()) / scale);
                    view! {
                        <span aria-hidden="true" class="inline-flex"><SlidingNumber value=value decimals=u32::from(scale > 1.0) duration=100u32 />{suffix}</span>
                        <span class="sr-only">{compact(target)}</span>
                    }.into_any()
                } else {
                    shown.get().map_or_else(|| "–".to_string(), compact).into_any()
                }}
                <span class="sr-only">" stars"</span>
            </span>
        </Button>
    }
}

#[cfg(test)]
mod tests {
    use super::compact;

    #[test]
    fn counts_are_shortened() {
        assert_eq!(compact(987), "987");
        assert_eq!(compact(1_000), "1k");
        assert_eq!(compact(21_449), "21.4k");
        assert_eq!(compact(999_949), "999.9k");
        assert_eq!(compact(999_950), "1M");
        assert_eq!(compact(3_120_000), "3.1M");
    }
}
