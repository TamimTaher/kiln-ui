//! A terminal session that plays itself in a small window: lines starting
//! with `$ ` are typed a character at a time behind a block cursor, the
//! others print whole after a pause. A timer steps through it once it is
//! in view. With reduced motion the whole session is printed at once.

use super::text_fx::{every, in_view, reduced_motion, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes terminal-text-cursor{50%{opacity:0}}";

/// How many characters of each line show at `step`, for the lines that
/// have started. A command takes a step per character after its prompt, an
/// output line one step; `pause` steps pass after each line.
pub fn shown_at(lines: &[&str], step: usize, pause: usize) -> Vec<usize> {
    let mut left = step;
    let mut shown = Vec::new();
    for line in lines {
        let total = line.chars().count();
        let Some(typed) = line.strip_prefix("$ ").map(|command| command.chars().count()) else {
            // Output: nothing until its step comes, then all of it.
            if left == 0 {
                break;
            }
            shown.push(total);
            left = left.saturating_sub(1 + pause);
            continue;
        };
        if left < typed {
            shown.push(total - typed + left);
            break;
        }
        shown.push(total);
        if left < typed + pause {
            break;
        }
        left -= typed + pause;
    }
    shown
}

#[component]
pub fn TerminalText(
    /// The session. Lines that start with `$ ` are typed; the others print whole.
    lines: Vec<&'static str>,
    /// The window's title.
    #[prop(optional, into)]
    title: String,
    /// The time per typed character, in milliseconds.
    #[prop(default = 45)]
    speed: u32,
    /// The wait after each line, in milliseconds.
    #[prop(default = 450)]
    pause: u32,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let pause = (pause / speed.max(1)) as usize;
    // Enough steps for every character and every pause.
    let end: usize = lines.iter().map(|line| line.chars().count() + pause + 1).sum();
    let step = RwSignal::new(0_usize);
    Effect::new(move |_| {
        if !seen.get() {
            return;
        }
        if reduced_motion() {
            step.set(end);
            return;
        }
        every(speed, move || step.update(|step| *step = (*step + 1).min(end)));
    });
    let spoken = lines.join("\n");
    view! {
        <span
            class=format!("block overflow-hidden rounded-lg border border-border bg-card text-start font-mono text-sm text-card-foreground {class}")
            data-slot="terminal-text"
            node_ref=root
        >
            <style>{STYLE}</style>
            <span class="sr-only whitespace-pre-line">{spoken}</span>
            <span aria-hidden="true" class="flex items-center gap-1.5 border-b border-border px-3 py-2">
                <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                <span class="ms-2 truncate text-xs text-muted-foreground">{title}</span>
            </span>
            <span aria-hidden="true" class="block whitespace-pre-wrap p-3 leading-relaxed" dir="ltr">
                {move || {
                    let shown = shown_at(&lines, step.get(), pause);
                    let last = shown.len().saturating_sub(1);
                    shown
                        .iter()
                        .enumerate()
                        .map(|(index, &count)| {
                            let line = lines[index];
                            let text: String = line.chars().take(count).collect();
                            let command = line.starts_with("$ ");
                            view! {
                                <span class=if command { "block" } else { "block text-muted-foreground" }>
                                    {text}
                                    {(index == last && command).then(|| view! {
                                        <span class="ms-px inline-block h-[1.1em] w-[0.55em] translate-y-[0.2em] bg-current motion-safe:animate-[terminal-text-cursor_1s_steps(1)_infinite]"></span>
                                    })}
                                </span>
                            }
                        })
                        .collect_view()
                }}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::shown_at;

    #[test]
    fn commands_are_typed_and_output_prints_whole() {
        let lines = ["$ ls", "a.txt"];
        assert_eq!(shown_at(&lines, 0, 2), [2]);
        assert_eq!(shown_at(&lines, 1, 2), [3]);
        // Typed, but still in its pause: the output hasn't started.
        assert_eq!(shown_at(&lines, 3, 2), [4]);
        assert_eq!(shown_at(&lines, 4, 2), [4]);
        assert_eq!(shown_at(&lines, 5, 2), [4, 5]);
        assert_eq!(shown_at(&lines, 99, 2), [4, 5]);
    }
}
