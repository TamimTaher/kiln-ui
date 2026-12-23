//! AI blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_UP, CHECK, CLOCK, LOADER_CIRCLE, PLUS, REFRESH, SPARKLES, SQUARE_TERMINAL, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::progress::Progress;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "ai",
    title: "AI",
    summary: "Screens for working with a model: a chat before its first message, a queue of agent tasks, and what an agent printed.",
    examples: &[
        ("ai-chat-empty-state", "Chat Empty State AI", "Chats", "An assistant before the first message: a greeting, four things to ask, and the prompt box. Choosing a suggestion fills the box."),
        ("ai-agent-task-queue", "Agent Task Queue AI", "Agents and tools", "The tasks an agent has been given: done, running with its progress, waiting, or failed with a way to retry."),
        ("ai-terminal-output", "Agent Terminal Output AI", "Code", "What an agent ran and what came back, in a terminal window: commands, output, a failure and the fix."),
    ],
    source: include_str!("ai.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "ai-chat-empty-state" => ai_chat_empty_state().into_any(),
        "ai-agent-task-queue" => ai_agent_task_queue().into_any(),
        "ai-terminal-output" => ai_terminal_output().into_any(),
        _ => ().into_any(),
    }
}

// <ai-chat-empty-state>
fn ai_chat_empty_state() -> impl IntoView {
    let prompt = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="flex flex-col items-center text-center">
                    <span class="flex size-12 items-center justify-center rounded-2xl bg-primary text-primary-foreground [&_svg]:size-6"><Icon d=SPARKLES /></span>
                    <h1 class="mt-4 text-2xl font-semibold tracking-tight">"What are we shipping today?"</h1>
                    <p class="mt-1 text-sm text-muted-foreground">"Ask about a release, a failure or a number."</p>
                </div>
                <div class="mt-8 grid gap-3 @lg:grid-cols-2">
                    {["Why did last night's deploy fail?", "Summarize this week's releases", "Which service is slowest right now?", "Draft a changelog for v2.8"]
                        .into_iter()
                        .map(|ask| view! {
                            <button type="button" class="cursor-pointer rounded-xl border border-border bg-card p-4 text-left text-sm hover:bg-muted" on:click=move |_| prompt.set(ask.to_string())>{ask}</button>
                        })
                        .collect_view()}
                </div>
                <form class="mt-6 flex items-end gap-2 rounded-2xl border border-border bg-card p-2 shadow-sm" on:submit=|ev| ev.prevent_default()>
                    <Textarea class="min-h-10 flex-1 resize-none border-0 shadow-none focus-visible:ring-0" attr:rows="1" attr:aria-label="Message" attr:placeholder="Ask anything" prop:value=move || prompt.get() on:input=move |ev| prompt.set(event_target_value(&ev)) />
                    <Button size=Size::Icon attr:r#type="submit" attr:aria-label="Send" disabled=Signal::derive(move || prompt.with(|text| text.trim().is_empty()))><Icon d=ARROW_UP /></Button>
                </form>
                <p class="mt-2 text-center text-xs text-muted-foreground">"Answers can be wrong. Check anything that matters."</p>
            </div>
        </section>
    }
}
// </ai-chat-empty-state>

// <ai-agent-task-queue>
fn ai_agent_task_queue() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Agent tasks"</h2>
                            <p class="text-sm text-muted-foreground">"One running, two waiting."</p>
                        </div>
                        <Button size=Size::Sm><Icon d=PLUS />"New task"</Button>
                    </div>
                    <ul class="mt-5 grid gap-3">
                        <li class="rounded-lg border border-border p-3">
                            <div class="flex items-center gap-3">
                                <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 [&_svg]:size-4"><Icon d=CHECK /></span>
                                <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Bump dependencies in web"</span><span class="block text-xs text-muted-foreground">"Done in 2 min · 14 files changed"</span></span>
                                <Button variant=Variant::Ghost size=Size::Sm>"View diff"</Button>
                            </div>

                        </li>
                        <li class="rounded-lg border border-border p-3">
                            <div class="flex items-center gap-3">
                                <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-primary/15 text-primary [&_svg]:size-4"><span class="animate-spin motion-reduce:animate-none"><Icon d=LOADER_CIRCLE /></span></span>
                                <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Find the cause of the queue stall"</span><span class="block text-xs text-muted-foreground">"Reading logs · step 4 of 7"</span></span>
                                <Button variant=Variant::Outline size=Size::Sm>"Stop"</Button>
                            </div>
                            <Progress aria_label="Progress of this task" value=57.0 class="mt-3" />
                        </li>
                        <li class="rounded-lg border border-border p-3">
                            <div class="flex items-center gap-3">
                                <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-muted text-muted-foreground [&_svg]:size-4"><Icon d=CLOCK /></span>
                                <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Write tests for the rollback API"</span><span class="block text-xs text-muted-foreground">"Waiting"</span></span>

                            </div>

                        </li>
                        <li class="rounded-lg border border-border p-3">
                            <div class="flex items-center gap-3">
                                <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-muted text-muted-foreground [&_svg]:size-4"><Icon d=CLOCK /></span>
                                <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Draft the v2.8 changelog"</span><span class="block text-xs text-muted-foreground">"Waiting"</span></span>

                            </div>

                        </li>
                        <li class="rounded-lg border border-border p-3">
                            <div class="flex items-center gap-3">
                                <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-destructive/15 text-destructive [&_svg]:size-4"><Icon d=X /></span>
                                <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Migrate the billing worker"</span><span class="block text-xs text-muted-foreground">"Failed: missing database permission"</span></span>
                                <Button variant=Variant::Outline size=Size::Sm><Icon d=REFRESH />"Retry"</Button>
                            </div>

                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </ai-agent-task-queue>

// <ai-terminal-output>
fn ai_terminal_output() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <div class="overflow-hidden rounded-xl border border-border bg-zinc-950 text-zinc-100 shadow-lg">
                    <div class="flex items-center gap-2 border-b border-white/10 px-4 py-2.5 text-xs text-zinc-400">
                        <span class="flex shrink-0  [&_svg]:size-4"><Icon d=SQUARE_TERMINAL /></span>"agent · fix/queue-stall"
                        <span class="ml-auto flex items-center gap-1.5"><span class="size-1.5 rounded-full bg-emerald-400"></span>"Finished in 48 s"</span>
                    </div>
                    <pre class="overflow-x-auto p-4 font-mono text-xs leading-relaxed"><code>
                <span class="block text-zinc-400">"$ cargo test -p queue"</span>
                <span class="block ">"running 42 tests"</span>
                <span class="block text-red-400">"test stalls_after_500_jobs ... FAILED"</span>
                <span class="block text-zinc-500">"  left: 500, right: 512"</span>
                <span class="block text-sky-300">"› The worker pool stops at its initial capacity. Raising the bound."</span>
                <span class="block text-zinc-400">"$ cargo test -p queue"</span>
                <span class="block ">"running 42 tests"</span>
                <span class="block text-emerald-400">"test result: ok. 42 passed; 0 failed"</span>
                <span class="block text-zinc-400">"$ git commit -m \"Let the worker pool grow past 500\""</span>
                <span class="block ">"[fix/queue-stall 9f3c2b7] 1 file changed, 3 insertions(+), 1 deletion(-)"</span>
                </code></pre>
                    <div class="flex items-center justify-between gap-3 border-t border-white/10 px-4 py-2.5 text-xs text-zinc-400">
                        <span>"3 commands · 1 file changed"</span>
                        <span class="flex gap-2"><Button variant=Variant::Ghost size=Size::Sm class="text-zinc-300 hover:bg-white/10 hover:text-white">"Discard"</Button><Button variant=Variant::Secondary size=Size::Sm>"Open pull request"</Button></span>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </ai-terminal-output>
