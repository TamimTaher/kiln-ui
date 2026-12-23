use super::icon::Icon;
use super::motion_highlight::{observe_motion_surface, SELECTION_SURFACE};
use std::time::Duration;
use leptos::html::Input;
use leptos::prelude::*;

const MINUS: &str = "M6 12h12";

/// Which characters a code may hold.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum OtpPattern {
    /// Anything.
    #[default]
    Any,
    /// 0 to 9 only. Phones show a number pad.
    Digits,
    /// Letters and digits.
    DigitsAndChars,
}

impl OtpPattern {
    fn allows(self, c: char) -> bool {
        match self {
            OtpPattern::Any => !c.is_whitespace(),
            OtpPattern::Digits => c.is_ascii_digit(),
            OtpPattern::DigitsAndChars => c.is_ascii_alphanumeric(),
        }
    }
}

/// A one-time code field with one box per character.
///
/// The boxes are drawn over one real `<input>` that holds the whole code, so
/// a screen reader hears a single text field, a phone offers the code from a
/// text message (`autocomplete="one-time-code"`), and pasting fills every
/// box at once. Typing only ever happens at the end of the code.
#[component]
pub fn InputOtp(
    /// How many characters the code has.
    #[prop(default = 6)]
    length: usize,
    /// How the boxes are grouped, such as `&[3, 3]`, with a dash between
    /// groups. One group when left out.
    #[prop(optional)]
    groups: Option<&'static [usize]>,
    /// The code, when you hold it. Pair it with `on_change`.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// The starting code, when the field holds it.
    #[prop(optional, into)]
    default_value: String,
    /// Runs with the code after every change.
    #[prop(optional, into)]
    on_change: Option<Callback<String>>,
    /// Runs once each time the last box is filled.
    #[prop(optional, into)]
    on_complete: Option<Callback<String>>,
    #[prop(optional)] pattern: OtpPattern,
    /// Animates arriving characters, the active ring, and code completion.
    #[prop(optional)] animated: bool,
    /// Names the field for screen readers when no `<label>` points at `id`.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    /// Submitted with a form under this name.
    #[prop(optional, into)]
    name: Option<String>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Red boxes and `aria-invalid`, such as after the server refuses a code.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let clean = move |text: &str| -> String {
        text.chars().filter(|&c| pattern.allows(c)).take(length).collect()
    };
    let start = value.map(|value| value.get_untracked()).unwrap_or(default_value);
    let code = RwSignal::new(clean(&start));
    let focused = RwSignal::new(false);
    let input = NodeRef::<Input>::new();
    let node = NodeRef::<leptos::html::Div>::new();
    if animated {
        Effect::new(move |_| {
            if let Some(root) = node.get() {
                observe_motion_surface(root.into(), "[data-slot=input-otp-slot][data-active]", "data-active");
            }
        });
    }
    let wave = RwSignal::new(false);
    let wave_timer = StoredValue::new(None::<TimeoutHandle>);
    let stop_wave = move || if let Some(handle) = wave_timer.try_update_value(Option::take).flatten() { handle.clear(); };
    if animated { on_cleanup(stop_wave); }
    if let Some(value) = value {
        Effect::new(move |_| code.set(clean(&value.get())));
    }
    // Mirror the code into the real input without disturbing typing.
    Effect::new(move |_| {
        let text = code.get();
        if let Some(element) = input.get() {
            if element.value() != text {
                element.set_value(&text);
            }
        }
    });
    let invalid = move || invalid.get().unwrap_or(false);
    let disabled = move || disabled.get().unwrap_or(false);

    // The caret always sits at the end; there is nothing to edit mid-code.
    let caret_to_end = move || {
        if let Some(element) = input.get() {
            let end = element.value().encode_utf16().count() as u32;
            let _ = element.set_selection_range(end, end);
        }
    };
    let on_input = move |ev: leptos::ev::Event| {
        let typed = event_target_value(&ev);
        let next = clean(&typed);
        if next != typed {
            if let Some(element) = input.get() {
                element.set_value(&next);
            }
        }
        let was_full = code.with_untracked(|code| code.chars().count() == length);
        if code.get_untracked() != next {
            code.set(next.clone());
            if let Some(on_change) = on_change {
                on_change.run(next.clone());
            }
        }
        if animated {
            stop_wave();
            wave.set(false);
            if !was_full && next.chars().count() == length {
                wave_timer.set_value(set_timeout_with_handle(move || { let _ = wave.try_set(true); }, Duration::from_millis(130)).ok());
            }
        }
        if !was_full && next.chars().count() == length {
            if let Some(on_complete) = on_complete {
                on_complete.run(next);
            }
        }
        caret_to_end();
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if matches!(ev.key().as_str(), "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End") {
            ev.prevent_default();
        }
    };

    let groups: Vec<usize> = groups.map(<[usize]>::to_vec).unwrap_or_else(|| vec![length]);
    let mut first = 0;
    let rendered = groups
        .into_iter()
        .enumerate()
        .map(|(n, size)| {
            let indexes = first..first + size;
            first += size;
            view! {
                {(n > 0)
                    .then(|| {
                        view! {
                            <div class="text-muted-foreground [&_svg]:size-4">
                                <Icon d=MINUS />
                            </div>
                        }
                    })}
                <div data-slot="input-otp-group" class="flex min-w-0 items-center">
                    {indexes
                        .map(|index| {
                            let char_at = move || code.with(|code| code.chars().nth(index));
                            let shown = animated.then(|| {
                                let shown = RwSignal::new(code.with_untracked(|code| code.chars().nth(index)));
                                let exit = StoredValue::new(None::<TimeoutHandle>);
                                let stop_exit = move || {
                                    if let Some(timer) = exit.try_update_value(Option::take).flatten() {
                                        timer.clear();
                                    }
                                };
                                on_cleanup(stop_exit);
                                Effect::new(move |_| {
                                    let current = char_at();
                                    stop_exit();
                                    if current.is_none() && shown.with_untracked(Option::is_some)
                                        && window().match_media("(prefers-reduced-motion: no-preference)").ok().flatten().is_some_and(|query| query.matches())
                                    {
                                        if let Ok(timer) = set_timeout_with_handle(move || {
                                            let _ = shown.try_set(None);
                                        }, Duration::from_millis(150)) {
                                            exit.set_value(Some(timer));
                                            return;
                                        }
                                    }
                                    shown.set(current);
                                });
                                shown
                            });
                            // The box the next character goes into; the last one once full.
                            let active = move || {
                                focused.get()
                                    && code.with(|code| code.chars().count()).min(length - 1) == index
                            };
                            view! {
                                <div
                                    data-slot="input-otp-slot"
                                    data-active=move || (animated && active()).then_some("")
                                    class=move || {
                                        format!(
                                            "group/otp-slot relative flex h-8 w-8 min-w-0 items-center justify-center border-y border-e text-sm transition-[color,box-shadow] first:rounded-s-control first:border-s last:rounded-e-control dark:bg-input/30 {}",
                                            match (active() && !animated, invalid()) {
                                                (true, true) => "z-10 border-destructive ring-3 ring-destructive/20",
                                                (true, false) => "z-10 border-ring ring-3 ring-ring/50",
                                                (false, true) => "border-destructive dark:border-destructive/50",
                                                (false, false) => "border-border dark:border-input",
                                            },
                                        )
                                    }
                                >
                                    {if let Some(shown) = shown {
                                        view! {
                                            <Show when=move || shown.with(Option::is_some)>
                                                <span data-slot="input-otp-character" style=format!("--otp-delay:{}ms", index * 35)
                                                    data-visible=move || char_at().is_some().then_some("")
                                                    data-wave=move || (char_at().is_some() && wave.get()).then_some("")
                                                    class="grid size-full place-items-center opacity-0 data-visible:opacity-100 motion-safe:origin-bottom motion-safe:scale-75 motion-safe:data-visible:scale-100 motion-safe:data-visible:starting:opacity-0 motion-safe:data-visible:starting:scale-75 motion-safe:transition-[opacity,scale] motion-safe:duration-150 motion-safe:data-visible:duration-200 motion-safe:data-wave:animate-[kiln-otp-wave_420ms_var(--otp-delay)_ease-out]"
                                                >{move || shown.get()}</span>
                                            </Show>
                                        }.into_any()
                                    } else { char_at.into_any() }}
                                    <Show when=move || active() && char_at().is_none()>
                                        <div class="pointer-events-none absolute inset-0 flex items-center justify-center group-has-[[data-slot=input-otp-character]]/otp-slot:opacity-0">
                                            <div class="h-4 w-px animate-caret-blink bg-foreground motion-reduce:animate-none"></div>
                                        </div>
                                    </Show>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            }
        })
        .collect_view();

    view! {
        <div
            node_ref=node
            dir="ltr"
            data-slot="input-otp"
            class=move || {
                format!(
                    "relative inline-flex min-w-0 max-w-full items-center gap-2 {} {class}",
                    if disabled() { "cursor-not-allowed opacity-50" } else { "" },
                )
            }
        >
            {animated.then(|| view! {
                <style>"@keyframes kiln-otp-wave { 40% { transform: translateY(-4px) } }"</style>
                <span aria-hidden="true" data-slot="selection-surface"
                    class=move || format!("{SELECTION_SURFACE} z-10! ring-3 {}", if invalid() { "ring-destructive/30" } else { "ring-ring/50" }) />
            })}
            <div aria-hidden="true" class="contents">
                {rendered}
            </div>
            <input
                node_ref=input
                id=id
                name=name
                required=required
                disabled=disabled
                aria-label=label
                aria-invalid=move || invalid().then_some("true")
                maxlength=length.to_string()
                inputmode=if pattern == OtpPattern::Digits { "numeric" } else { "text" }
                autocomplete="one-time-code"
                spellcheck="false"
                autocapitalize="off"
                class="absolute inset-0 size-full cursor-text border-0 bg-transparent text-base text-transparent caret-transparent outline-none selection:bg-transparent disabled:cursor-not-allowed"
                on:input=on_input
                on:keydown=on_keydown
                on:focus=move |_| {
                    focused.set(true);
                    caret_to_end();
                }
                on:blur=move |_| focused.set(false)
                on:click=move |_| caret_to_end()
                on:select=move |_| caret_to_end()
            />
        </div>
    }
}
