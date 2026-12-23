use super::calendar::{Day, ENGLISH};
use super::icon::Icon;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const LEFT: &str = "M15 18l-6-6 6-6";
const RIGHT: &str = "M9 18l6-6-6-6";

/// A strip of days between two arrows that page through them, for picking a
/// day close to today. Each day is a toggle button; one is in the tab
/// order, and the arrow keys move between days, paging past the ends.
#[component]
pub fn MiniCalendar(
    /// How many days show; the arrows page by as many.
    #[prop(default = 5)]
    days: usize,
    /// The selected day, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<Option<Day>>>,
    #[prop(optional)] default_value: Option<Day>,
    #[prop(optional, into)] on_value_change: Option<Callback<Day>>,
    /// The first day in view, when you move it yourself. Today otherwise.
    #[prop(optional, into)]
    start: Option<RwSignal<Day>>,
    /// Extra classes for a day, such as dimmed weekends.
    #[prop(optional, into)]
    day_class: Option<Callback<Day, String>>,
    /// Says what the day is for, such as Delivery day.
    #[prop(into)]
    label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let today = Day::today();
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let start = start.unwrap_or_else(|| RwSignal::new(today));
    let size = days as i64;
    let focused = RwSignal::new(None::<Day>);
    let root = NodeRef::<leptos::html::Div>::new();
    let shown = move || (0..size).map(|i| start.get().add_days(i)).collect::<Vec<_>>();
    // The day in the tab order: the last moved to, the selected day, today
    // or the first, whichever is in view first.
    let tab_stop = move || {
        let days = shown();
        [focused.get(), value.get(), Some(today)].into_iter().flatten().find(|d| days.contains(d)).unwrap_or(days[0])
    };
    let page = move |by: i64| start.update(|s| *s = s.add_days(by * size));
    let focus = move |day: Day| {
        let first = start.get_untracked();
        let offset = day.ordinal() - first.ordinal();
        if !(0..size).contains(&offset) {
            start.set(first.add_days(offset.div_euclid(size) * size));
        }
        focused.set(Some(day));
        set_timeout(
            move || {
                let button = root
                    .get_untracked()
                    .and_then(|root| root.query_selector(&format!("[data-day='{}']", day.iso())).ok().flatten())
                    .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
                if let Some(button) = button {
                    let _ = button.focus();
                }
            },
            std::time::Duration::ZERO,
        );
    };
    let key = move |ev: leptos::ev::KeyboardEvent, day: Day| {
        let rtl = root.get_untracked().is_some_and(|root| root.matches(":dir(rtl)").unwrap_or(false));
        let forward = if rtl { -1 } else { 1 };
        let days = shown();
        let to = match ev.key().as_str() {
            "ArrowLeft" => day.add_days(-forward),
            "ArrowRight" => day.add_days(forward),
            "Home" => days[0],
            "End" => days[days.len() - 1],
            "PageUp" => day.add_days(-size),
            "PageDown" => day.add_days(size),
            _ => return,
        };
        ev.prevent_default();
        focus(to);
    };
    let pick = move |day: Day| {
        value.set(Some(day));
        focused.set(Some(day));
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(day);
        }
    };
    let nav = "inline-flex size-7 shrink-0 items-center justify-center rounded-lg text-foreground outline-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 [&_svg]:size-4 rtl:[&_svg]:rotate-180";
    let label_count = if days == 1 { "day".to_string() } else { format!("{days} days") };
    view! {
        <div
            node_ref=root
            role="group"
            aria-label=label
            data-slot="mini-calendar"
            class=format!("inline-flex items-center gap-1 rounded-[10px] border border-border bg-background p-1.5 {class}")
        >
            <button type="button" aria-label=format!("Previous {label_count}") class=nav on:click=move |_| page(-1)>
                <Icon d=LEFT />
            </button>
            <div class="flex items-center gap-1">
                {move || {
                    shown()
                        .into_iter()
                        .map(|day| {
                            let selected = move || value.get() == Some(day);
                            let weekday = ENGLISH.weekdays_long[day.weekday() as usize];
                            let month = ENGLISH.months[day.month as usize - 1];
                            let extra = day_class.map(|f| f.run(day)).unwrap_or_default();
                            view! {
                                <button
                                    type="button"
                                    data-day=day.iso()
                                    data-weekend=matches!(day.weekday(), 0 | 6).then_some("")
                                    aria-label=format!("{weekday}, {month} {}, {}", day.day, day.year)
                                    aria-pressed=move || selected().to_string()
                                    aria-current=(day == today).then_some("date")
                                    tabindex=move || if tab_stop() == day { "0" } else { "-1" }
                                    class=move || {
                                        let look = if selected() {
                                            "bg-primary text-primary-foreground hover:bg-primary/80"
                                        } else if day == today {
                                            "bg-muted text-foreground hover:bg-muted"
                                        } else {
                                            "hover:bg-muted"
                                        };
                                        format!("group/day inline-flex h-12 w-11 flex-col items-center justify-center gap-0.5 rounded-control px-0 py-1 text-sm font-normal outline-none focus-visible:ring-3 focus-visible:ring-ring/50 {look} {extra}")
                                    }
                                    on:click=move |_| pick(day)
                                    on:keydown=move |ev| key(ev, day)
                                >
                                    <span class=move || {
                                        if selected() {
                                            "text-[0.625rem] font-medium uppercase leading-none text-primary-foreground/75"
                                        } else {
                                            "text-[0.625rem] font-medium uppercase leading-none text-muted-foreground"
                                        }
                                    }>{month[..3].to_string()}</span>
                                    <span class="text-sm font-semibold tabular-nums leading-none">{day.day}</span>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>
            <button type="button" aria-label=format!("Next {label_count}") class=nav on:click=move |_| page(1)>
                <Icon d=RIGHT />
            </button>
        </div>
    }
}
