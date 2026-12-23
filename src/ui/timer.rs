use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::prelude::*;
use std::time::Duration;
use web_sys::js_sys::Date;

const PLAY: &str = "M6 3l14 9-14 9z";
const PAUSE: &str = "M14 4h4v16h-4zM6 4h4v16H6z";

/// One unit of the time on show.
#[derive(Clone, Copy, PartialEq)]
pub enum TimeUnit {
    Days,
    Hours,
    Minutes,
    Seconds,
    Milliseconds,
}

impl TimeUnit {
    fn of(self, ms: f64) -> String {
        let ms = ms.max(0.0) as u64;
        match self {
            TimeUnit::Days => format!("{:02}", ms / 86_400_000),
            TimeUnit::Hours => format!("{:02}", ms / 3_600_000 % 24),
            TimeUnit::Minutes => format!("{:02}", ms / 60_000 % 60),
            TimeUnit::Seconds => format!("{:02}", ms / 1000 % 60),
            TimeUnit::Milliseconds => format!("{:03}", ms % 1000),
        }
    }

    fn name(self) -> &'static str {
        match self {
            TimeUnit::Days => "Days",
            TimeUnit::Hours => "Hours",
            TimeUnit::Minutes => "Minutes",
            TimeUnit::Seconds => "Seconds",
            TimeUnit::Milliseconds => "Milliseconds",
        }
    }
}

/// What a `TimerTrigger` does.
#[derive(Clone, Copy, PartialEq)]
pub enum TimerAction {
    Start,
    Pause,
    Resume,
    Reset,
    Restart,
}

#[derive(Clone, Copy)]
struct TimerCtx {
    /// The time on show, in milliseconds.
    shown: Signal<f64>,
    running: RwSignal<bool>,
    started: RwSignal<bool>,
    done: RwSignal<bool>,
    elapsed: RwSignal<f64>,
}

impl TimerCtx {
    fn act(self, action: TimerAction) {
        match action {
            TimerAction::Start | TimerAction::Resume => {
                self.started.set(true);
                self.running.set(true);
            }
            TimerAction::Pause => self.running.set(false),
            TimerAction::Reset => {
                self.running.set(false);
                self.started.set(false);
                self.done.set(false);
                self.elapsed.set(0.0);
            }
            TimerAction::Restart => {
                self.done.set(false);
                self.elapsed.set(0.0);
                self.started.set(true);
                self.running.set(true);
            }
        }
    }

    /// Whether `action` applies now; triggers that don't are hidden.
    fn applies(self, action: TimerAction) -> bool {
        let (running, started, done) = (self.running.get(), self.started.get(), self.done.get());
        match action {
            TimerAction::Start => !started && !done,
            TimerAction::Pause => running,
            TimerAction::Resume => started && !running && !done,
            TimerAction::Reset => started && !done,
            TimerAction::Restart => done,
        }
    }
}

/// A countdown or a stopwatch. Times are in milliseconds. Put a
/// `TimerArea` with `TimerItem`s inside, and the triggers you need.
#[component]
pub fn Timer(
    /// Where the clock starts.
    #[prop(optional)]
    start_ms: f64,
    /// Where a count up stops. A countdown always stops at zero.
    #[prop(optional)]
    target_ms: Option<f64>,
    #[prop(optional)] countdown: bool,
    #[prop(optional)] auto_start: bool,
    /// Milliseconds between ticks.
    #[prop(default = 1000)]
    interval_ms: u64,
    /// Runs with the time on show after each tick.
    #[prop(optional, into)]
    on_tick: Option<Callback<f64>>,
    #[prop(optional, into)] on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let elapsed = RwSignal::new(0.0);
    let running = RwSignal::new(auto_start);
    let started = RwSignal::new(auto_start);
    let done = RwSignal::new(false);
    let shown = Signal::derive(move || {
        let e = elapsed.get();
        if countdown { (start_ms - e).max(0.0) } else { target_ms.map_or(start_ms + e, |t| (start_ms + e).min(t)) }
    });
    let last = StoredValue::new(Date::now());
    if let Ok(timer) = set_interval_with_handle(
        move || {
            let now = Date::now();
            let delta = now - last.get_value();
            last.set_value(now);
            if !running.get_untracked() {
                return;
            }
            elapsed.update(|e| *e += delta);
            let at = shown.get_untracked();
            if let Some(on_tick) = on_tick {
                on_tick.run(at);
            }
            let finished = if countdown { at <= 0.0 } else { target_ms.is_some_and(|t| at >= t) };
            if finished {
                running.set(false);
                done.set(true);
                if let Some(on_complete) = on_complete {
                    on_complete.run(());
                }
            }
        },
        Duration::from_millis(interval_ms),
    ) {
        on_cleanup(move || timer.clear());
    }
    provide_context(TimerCtx { shown, running, started, done, elapsed });
    view! {
        <div data-slot="timer" class=format!("flex min-w-0 flex-col items-start gap-4 text-foreground {class}")>
            {children()}
        </div>
    }
}

/// The clock: a `timer` region labeled with the whole time, such as
/// 0 days 00:04:59.
#[component]
pub fn TimerArea(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let timer = expect_context::<TimerCtx>();
    let spoken = move || {
        let ms = timer.shown.get();
        format!(
            "{} days {}:{}:{}",
            TimeUnit::Days.of(ms).trim_start_matches('0').parse::<u64>().unwrap_or(0),
            TimeUnit::Hours.of(ms),
            TimeUnit::Minutes.of(ms),
            TimeUnit::Seconds.of(ms)
        )
    };
    view! {
        <div
            role="timer"
            aria-label=spoken
            data-slot="timer-area"
            class=format!("flex items-center gap-2 has-[[data-slot=timer-item-label]]:items-start {class}")
        >
            {children()}
        </div>
    }
}

/// One unit's number, with its name under it (or beside it, `horizontal`).
#[component]
pub fn TimerItem(
    unit: TimeUnit,
    /// Shows the unit's name, such as Minutes.
    #[prop(optional)]
    labeled: bool,
    #[prop(optional)] horizontal: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let timer = expect_context::<TimerCtx>();
    view! {
        <div
            data-orientation=if horizontal { "horizontal" } else { "vertical" }
            class="flex items-center gap-1.5 data-[orientation=horizontal]:flex-row data-[orientation=vertical]:flex-col data-[orientation=vertical]:gap-0"
        >
            <div
                data-slot="timer-item"
                class=format!("w-fit min-w-[2.5ch] text-center text-3xl font-semibold tabular-nums tracking-wider text-foreground {class}")
            >
                {move || unit.of(timer.shown.get())}
            </div>
            {labeled.then(|| view! { <div data-slot="timer-item-label" class="text-xs text-muted-foreground">{unit.name()}</div> })}
        </div>
    }
}

/// The mark between two units, a colon unless you give it children.
#[component]
pub fn TimerSeparator(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <div aria-hidden="true" data-slot="timer-separator" class=format!("text-2xl font-semibold text-muted-foreground {class}")>
            {children.map_or_else(|| ":".into_any(), |children| children().into_any())}
        </div>
    }
}

/// A row for the triggers.
#[component]
pub fn TimerControl(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="timer-control" class=format!("flex items-center gap-2 {class}")>{children()}</div> }
}

/// A button that starts, pauses, resumes, resets or restarts the timer.
/// It hides while its action doesn't apply, unless `keep` is set.
#[component]
pub fn TimerTrigger(
    action: TimerAction,
    /// Stays on screen even when the action doesn't apply.
    #[prop(optional)]
    keep: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let timer = expect_context::<TimerCtx>();
    view! {
        <Button
            variant=Variant::Outline
            size=Size::Sm
            class=class
            attr:hidden=move || !keep && !timer.applies(action)
            on:click=move |_| timer.act(action)
        >
            {children()}
        </Button>
    }
}

/// One icon button that starts or resumes the timer, and pauses it while it
/// runs.
#[component]
pub fn TimerPlay(#[prop(optional, into)] class: String) -> impl IntoView {
    let timer = expect_context::<TimerCtx>();
    let toggle = move |_| {
        if timer.running.get_untracked() {
            timer.act(TimerAction::Pause);
        } else if timer.done.get_untracked() {
            timer.act(TimerAction::Restart);
        } else {
            timer.act(TimerAction::Start);
        }
    };
    view! {
        <Button
            variant=Variant::Outline
            size=Size::IconSm
            class=class
            attr:aria-label=move || if timer.running.get() { "Pause" } else { "Start" }
            on:click=toggle
        >
            {move || if timer.running.get() { view! { <Icon d=PAUSE /> } } else { view! { <Icon d=PLAY /> } }}
        </Button>
    }
}
