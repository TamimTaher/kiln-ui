//! A Button that says the action worked: green spreads from its center,
//! a check draws itself and the label gives way to "Saved", then it all
//! goes back after a moment. It turns on by itself when pressed, or you
//! hold `success` and set it when your own work is done. Both labels
//! share one grid cell, so the width holds. With reduced motion the
//! change only fades.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;

/// Both labels share one grid cell; each fades and slides in when the state is its own.
const ROW: &str = "invisible col-start-1 row-start-1 inline-flex items-center justify-center gap-[inherit] opacity-0 transition-[opacity,translate,visibility] duration-200 ease-out motion-reduce:translate-none";

/// Use `on_press` for the action, not `on:click`: it isn't called while
/// the success shows.
#[component]
pub fn SuccessButton(
    /// Whether the success shows, when you hold that: set it once your
    /// work is done. Without it, a press shows the success right away.
    #[prop(optional)]
    success: Option<RwSignal<bool>>,
    /// The label while the success shows.
    #[prop(default = "Done".to_string(), into)]
    success_label: String,
    /// How long the success stays, in milliseconds. 0 keeps it.
    #[prop(default = 2000)]
    reset_delay: u64,
    /// Runs on a press, unless the success is showing.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
    /// The success color, any CSS color a white label reads on.
    #[prop(optional, into)]
    success_color: Option<String>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label at rest; it names the button in both states.
    children: ChildrenFn,
) -> impl IntoView {
    let own = success.is_none();
    let success = success.unwrap_or_else(|| RwSignal::new(false));
    // The success goes away by itself.
    Effect::new(move |_| {
        if success.get() && reset_delay > 0 {
            if let Ok(timer) = set_timeout_with_handle(move || { let _ = success.try_set(false); }, Duration::from_millis(reset_delay)) {
                on_cleanup(move || timer.clear());
            }
        }
    });
    let press = move |ev: ev::MouseEvent| {
        if success.get_untracked() {
            ev.prevent_default();
            return;
        }
        if let Some(cb) = on_press {
            cb.run(());
        }
        if own {
            success.set(true);
        }
    };
    let spoken = success_label.clone();
    view! {
        <Button
            attr:aria-disabled=move || success.get().then_some("true")
            attr:style=success_color.map(|c| format!("--success-button-color:{c}"))
            // Done, not broken: the label stays at full strength.
            class=format!("overflow-hidden aria-disabled:opacity-100 [&>span]:rounded-[inherit] {class}")
            on:click=press
            size=size
            variant=variant
        >
            <span class="group/success contents" data-slot="success-button-state" data-state=move || if success.get() { "success" } else { "idle" }>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute -inset-px rounded-[inherit] bg-(--success-button-color,var(--color-emerald-700)) transition-[clip-path] duration-400 ease-out [clip-path:circle(0%_at_50%_50%)] group-data-[state=success]/success:[clip-path:circle(75%_at_50%_50%)] motion-reduce:transition-none"
                    data-slot="success-button-fill"
                ></span>
                <span class="sr-only">{children()}</span>
                <span aria-hidden="true" class="relative grid">
                    <span class=format!("{ROW} -translate-y-2 group-data-[state=idle]/success:visible group-data-[state=idle]/success:translate-y-0 group-data-[state=idle]/success:opacity-100")>
                        {children()}
                    </span>
                    <span class=format!("{ROW} translate-y-2 text-white group-data-[state=success]/success:visible group-data-[state=success]/success:translate-y-0 group-data-[state=success]/success:opacity-100")>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
                            // Drawn from its short leg once the green is there.
                            <path
                                class="transition-[stroke-dashoffset] delay-150 duration-300 ease-out [stroke-dasharray:1] [stroke-dashoffset:1] group-data-[state=success]/success:[stroke-dashoffset:0] motion-reduce:transition-none"
                                d="M4 12.5l5 5L20 6.5"
                                pathLength="1"
                            />
                        </svg>
                        {success_label}
                    </span>
                </span>
                <span class="sr-only" data-slot="success-button-status" role="status">
                    {move || success.get().then(|| spoken.clone())}
                </span>
            </span>
        </Button>
    }
}
