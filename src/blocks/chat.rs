//! Chat blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CAMERA, FILE, IMAGE, MAP_PIN, MIC, PLUS, SEND, SPARKLES};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::select::{Select, SelectSize};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "chat",
    title: "Chat",
    summary: "Conversations: with an assistant that answers, at a support desk that assigns, and with things to attach.",
    examples: &[
        ("chat-ai-assistant", "AI Assistant Chat", "Assistants", "A chat with an assistant. Sending a message adds it to the thread, and a canned answer follows."),
        ("chat-agent-assignment", "Agent Assignment Chat", "Support desks", "A support conversation with who is handling it in the header. Changing the agent leaves a note in the thread."),
        ("chat-attachment-menu", "Attachment Menu Chat", "Media and files", "A chat composer with a plus button that opens a menu of things to attach."),
    ],
    source: include_str!("chat.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "chat-ai-assistant" => chat_ai_assistant().into_any(),
        "chat-agent-assignment" => chat_agent_assignment().into_any(),
        "chat-attachment-menu" => chat_attachment_menu().into_any(),
        _ => ().into_any(),
    }
}

// <chat-ai-assistant>
fn chat_ai_assistant() -> impl IntoView {
    let thread = RwSignal::new(vec![
        (false, "Morning. Anything you want to know about last night's releases?".to_string()),
        (true, "Did anything roll back?".to_string()),
        (false, "One: web@4.1.0, at 17:03, after errors rose to 2%. It was restored in 40 seconds.".to_string()),
    ]);
    let draft = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-md">
                <div class="flex h-[30rem] flex-col overflow-hidden rounded-xl border border-border bg-card">
                    <header class="flex items-center gap-3 border-b border-border px-4 py-3">
                        <span class="flex size-8 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SPARKLES /></span>
                        <span class="text-sm"><span class="block font-medium">"Release assistant"</span><span class="block text-xs text-muted-foreground">"Answers from your last 30 days of releases"</span></span>
                    </header>
                    <div class="flex flex-1 flex-col gap-3 overflow-y-auto p-4">
                        {move || thread.get()
                            .into_iter()
                            .map(|(mine, text)| view! { <p class={if mine { "ml-auto max-w-[80%] rounded-2xl rounded-br-md bg-primary px-4 py-2 text-sm text-primary-foreground" } else { "max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-4 py-2 text-sm" }}>{text}</p> })
                            .collect_view()}
                    </div>
                    <form class="flex gap-2 border-t border-border p-3" on:submit=move |ev| {
                        ev.prevent_default();
                        let text = draft.get_untracked().trim().to_string();
                        if !text.is_empty() {
                            thread.update(|all| {
                                all.push((true, text));
                                // A stand-in for the model.
                                all.push((false, "I looked: three releases touched that service this week, and none of them failed.".to_string()));
                            });
                            draft.set(String::new());
                        }
                    }>
                        <Input attr:aria-label="Message" attr:placeholder="Ask about a release" prop:value=move || draft.get() on:input=move |ev| draft.set(event_target_value(&ev)) />
                        <Button size=Size::Icon attr:r#type="submit" attr:aria-label="Send"><Icon d=SEND /></Button>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </chat-ai-assistant>

// <chat-agent-assignment>
fn chat_agent_assignment() -> impl IntoView {
    let agent = RwSignal::new("Leo".to_string());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-md">
                <div class="flex h-[30rem] flex-col overflow-hidden rounded-xl border border-border bg-card">
                    <header class="flex items-center gap-3 border-b border-border px-4 py-3">
                        <Avatar class="size-8"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                        <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Dana Novak"</span><span class="block truncate text-xs text-muted-foreground">"Kestrel · Business plan"</span></span>
                        <Select label="Assigned to" size=SelectSize::Sm value=agent on_change=Callback::new(move |next| agent.set(next))>
                            <option value="Unassigned">"Unassigned"</option>
                            <option value="Leo">"Leo"</option>
                            <option value="Tom">"Tom"</option>
                            <option value="Maya">"Maya"</option>
                        </Select>
                    </header>
                    <div class="flex flex-1 flex-col gap-3 overflow-y-auto p-4">
                        <p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-4 py-2 text-sm">"Our deploys have been queued for ten minutes. Is something down?"</p>
                        <p class="ml-auto max-w-[80%] rounded-2xl rounded-br-md bg-primary px-4 py-2 text-sm text-primary-foreground">"Checking now. Which project is it?"</p>
                        <p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-4 py-2 text-sm">"billing-worker, in the Frankfurt region."</p>
                        <p class="mx-auto rounded-full bg-muted px-3 py-1 text-xs text-muted-foreground" role="status">
                            {move || match agent.get().as_str() {
                                "Unassigned" => "Nobody is assigned to this conversation".to_string(),
                                name => format!("Assigned to {name} just now"),
                            }}
                        </p>
                    </div>
                    <div class="flex gap-2 border-t border-border p-3">
                        <Input attr:aria-label="Reply" attr:placeholder="Write a reply" />
                        <Button>"Send"</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </chat-agent-assignment>

// <chat-attachment-menu>
fn chat_attachment_menu() -> impl IntoView {
    let open = RwSignal::new(true);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-md">
                <div class="flex h-[30rem] flex-col overflow-hidden rounded-xl border border-border bg-card">
                    <header class="flex items-center gap-3 border-b border-border px-4 py-3">
                        <Avatar class="size-8"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Jonas Keller"</span><span class="block text-xs text-emerald-600">"Online"</span></span>
                    </header>
                    <div class="flex flex-1 flex-col gap-3 overflow-y-auto p-4">
                        <p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-4 py-2 text-sm">"Can you send the screenshot of the failing step?"</p>
                        <p class="ml-auto max-w-[80%] rounded-2xl rounded-br-md bg-primary px-4 py-2 text-sm text-primary-foreground">"One second."</p>
                    </div>
                    <div class="relative border-t border-border p-3">
                        <div class="absolute bottom-full left-3 mb-2 grid w-56 gap-0.5 rounded-xl border border-border bg-popover p-1.5 shadow-lg" class:hidden=move || !open.get() role="menu" aria-label="Attach">
                            {[(IMAGE, "Photo or video"), (FILE, "File"), (CAMERA, "Take a picture"), (MAP_PIN, "Location"), (MIC, "Voice message")]
                                .into_iter()
                                .map(|(mark, name)| view! {
                                    <button type="button" role="menuitem" class="flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-muted [&_svg]:size-4" on:click=move |_| open.set(false)><Icon d=mark />{name}</button>
                                })
                                .collect_view()}
                        </div>
                        <div class="flex gap-2">
                            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Attach something" attr:aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|open| *open = !*open)>
                                <span class="flex transition-transform" class:rotate-45=move || open.get()><Icon d=PLUS /></span>
                            </Button>
                            <Input attr:aria-label="Message" attr:placeholder="Message" />
                            <Button size=Size::Icon attr:aria-label="Send"><Icon d=SEND /></Button>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </chat-attachment-menu>
