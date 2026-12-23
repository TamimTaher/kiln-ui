//! Live examples for Message.

use crate::site::Gallery;
use crate::ui::attachment::Attachment;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::clipboard::CopyButton;
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::bubble::{Bubble, BubblePosition, BubbleVariant};
use crate::ui::message::{Message, MessageAlign, MessageAvatar, MessageContent, MessageFooter, MessageGroup, MessageHeader};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "message",
    title: "Message",
    summary: "Conversation rows with avatars, metadata, and aligned replies.",
    examples: &[
        ("message-conversation-layout", "Message Conversation Layout", "Message", "Show grouped messages from the same sender and a reply aligned to the other side."),
        ("message-avatar-alignment", "Message with Avatars", "Message", "Avatars follow the alignment of incoming and outgoing messages."),
        ("message-grouped-replies", "Grouped Messages", "Message", "A shared avatar sits next to the last reply in a sequence."),
        ("message-header-footer", "Message Header and Footer", "Message", "Name the sender, include a time, and show a delivery state under the message."),
        ("message-footer-actions", "Message Actions", "Message", "Copy a reply or mark it helpful without leaving the thread."),
        ("message-file-attachment", "Message with Attachment", "Message", "Show a file alongside a reply and remove it from the example."),
    ],
    source: include_str!("message.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "message-conversation-layout" => example().into_any(),
        "message-avatar-alignment" => message_avatar_alignment().into_any(),
        "message-grouped-replies" => message_grouped_replies().into_any(),
        "message-header-footer" => message_header_footer().into_any(),
        "message-footer-actions" => message_footer_actions().into_any(),
        "message-file-attachment" => message_file_attachment().into_any(),
        _ => ().into_any(),
    }
}

// <message-avatar-alignment>
fn message_avatar_alignment() -> impl IntoView {
    view! {
        <MessageGroup class="w-full max-w-sm gap-3">
            <Message label="Mina">
                <MessageAvatar><Avatar><AvatarFallback>"MR"</AvatarFallback></Avatar></MessageAvatar>
                <MessageContent><Bubble>"The north entrance is open."</Bubble></MessageContent>
            </Message>
            <Message align=MessageAlign::End label="Your reply">
                <MessageAvatar><Avatar><AvatarFallback>"JD"</AvatarFallback></Avatar></MessageAvatar>
                <MessageContent><Bubble variant=BubbleVariant::Outgoing>"I’m on my way."</Bubble></MessageContent>
            </Message>
        </MessageGroup>
    }
}
// </message-avatar-alignment>

// <message-grouped-replies>
fn message_grouped_replies() -> impl IntoView {
    view! {
        <MessageGroup class="w-full max-w-sm">
            <Message label="Earlier reply from Mina">
                <MessageAvatar />
                <MessageContent><Bubble position=BubblePosition::First>"Both entrances are open."</Bubble></MessageContent>
            </Message>
            <Message label="Latest reply from Mina">
                <MessageAvatar><Avatar><AvatarFallback>"MR"</AvatarFallback></Avatar></MessageAvatar>
                <MessageContent><Bubble position=BubblePosition::Last>"The lift is next to reception."</Bubble></MessageContent>
            </Message>
        </MessageGroup>
    }
}
// </message-grouped-replies>

// <message-header-footer>
fn message_header_footer() -> impl IntoView {
    view! {
        <Message align=MessageAlign::End class="w-full max-w-sm" label="Your message at 2:15 pm">
            <MessageContent>
                <MessageHeader><strong>"You"</strong><time datetime="14:15" class="text-muted-foreground">"2:15 pm"</time></MessageHeader>
                <Bubble variant=BubbleVariant::Outgoing>"The revised schedule is ready."</Bubble>
                <MessageFooter>"Read at 2:16 pm"</MessageFooter>
            </MessageContent>
        </Message>
    }
}
// </message-header-footer>

// <message-footer-actions>
fn message_footer_actions() -> impl IntoView {
    let helpful = RwSignal::new(false);
    let reply = "Meet by the north entrance at noon.";
    view! {
        <Message class="w-full max-w-sm" label="Visit instructions">
            <MessageContent>
                <Bubble>{reply}</Bubble>
                <MessageFooter>
                    <CopyButton value=reply.to_string() variant=Variant::Ghost size=Size::IconSm />
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || helpful.get().to_string()
                        on:click=move |_| helpful.update(|liked| *liked = !*liked)>
                        "Helpful"
                    </Button>
                </MessageFooter>
            </MessageContent>
        </Message>
    }
}
// </message-footer-actions>

// <message-file-attachment>
fn message_file_attachment() -> impl IntoView {
    let removed = RwSignal::new(false);
    view! {
        <Message class="w-full max-w-sm" label="Mina shared a file">
            <MessageAvatar><Avatar><AvatarFallback>"MR"</AvatarFallback></Avatar></MessageAvatar>
            <MessageContent class="w-full">
                <Bubble>"Here’s the latest schedule."</Bubble>
                <Show when=move || !removed.get() fallback=move || view! { <span role="status" class="text-xs">"Attachment removed."</span> }>
                    <Attachment name="Schedule.pdf" description="PDF · 420 KB"
                        actions=move || view! {
                            <Button size=Size::Sm variant=Variant::Ghost on:click=move |_| removed.set(true)>"Remove"</Button>
                        } />
                </Show>
            </MessageContent>
        </Message>
    }
}
// </message-file-attachment>

// <message-conversation-layout>
// <hero>
fn example() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md gap-4">
            <MessageGroup>
                <Message label="Mina, 2:04 pm">
                    <MessageAvatar><Avatar><AvatarFallback>"MR"</AvatarFallback></Avatar></MessageAvatar>
                    <MessageContent>
                        <MessageHeader><strong>"Mina"</strong><time datetime="14:04" class="text-muted-foreground">"2:04 pm"</time></MessageHeader>
                        <Bubble position=BubblePosition::First>"I’ve attached the schedule."</Bubble>
                    </MessageContent>
                </Message>
                <Message label="Mina, follow-up">
                    <MessageAvatar />
                    <MessageContent>
                        <Bubble position=BubblePosition::Last>"Could you review the afternoon sessions?"</Bubble>
                    </MessageContent>
                </Message>
            </MessageGroup>
            <Message align=MessageAlign::End label="Your reply">
                <MessageContent>
                    <Bubble variant=BubbleVariant::Outgoing>"I’ll check them before 4 pm."</Bubble>
                    <MessageFooter>"Delivered"</MessageFooter>
                </MessageContent>
            </Message>
        </div>
    }
}
// </hero>
// </message-conversation-layout>
