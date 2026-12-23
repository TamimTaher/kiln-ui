//! Live examples for Bubble.

use crate::site::Gallery;
use crate::ui::bubble::{
    Bubble, BubbleAlign, BubbleGroup, BubblePosition, BubbleQuote, BubbleReaction,
    BubbleReactionSide, BubbleReactions, BubbleVariant,
};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::icon::Icon;
use crate::ui::popover::{
    Popover, PopoverClose, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle,
    PopoverTrigger,
};
use crate::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "bubble",
    title: "Bubble",
    summary: "Message surfaces for replies, quoted text, and reactions.",
    examples: &[
        ("bubble-replies-reactions", "Chat Bubbles with Reactions", "Bubble", "Open a quoted reply and toggle a reaction."),
        ("bubble-tone-variants", "Bubble Variants", "Bubble", "Compare filled, secondary, muted, tinted, outlined, destructive, and full-width ghost surfaces."),
        ("bubble-start-and-end", "Bubble Alignment", "Bubble", "Place replies at either conversation edge with logical alignment."),
        ("bubble-grouped-replies", "Grouped Bubbles", "Bubble", "Stack consecutive replies and adjust their shared corners."),
        ("bubble-link-and-action", "Bubble Links and Buttons", "Bubble", "Use a bubble as a native link or a keyboard-operable action."),
        ("bubble-reaction-placement", "Bubble Reaction Placement", "Bubble", "Toggle reactions on either edge or put a reply action beside a reaction."),
        ("bubble-show-more", "Collapsible Bubble", "Bubble", "Expand a long reply to see more detail."),
        ("bubble-read-receipt", "Bubble with Tooltip", "Bubble", "Focus or hover the checkmark to see the read receipt."),
        ("bubble-error-details", "Bubble with Popover", "Bubble", "Open the information button on a failed message to see what happened."),
    ],
    source: include_str!("bubble.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "bubble-replies-reactions" => example().into_any(),
        "bubble-tone-variants" => bubble_tone_variants().into_any(),
        "bubble-start-and-end" => bubble_start_and_end().into_any(),
        "bubble-grouped-replies" => bubble_grouped_replies().into_any(),
        "bubble-link-and-action" => bubble_link_and_action().into_any(),
        "bubble-reaction-placement" => bubble_reaction_placement().into_any(),
        "bubble-show-more" => bubble_show_more().into_any(),
        "bubble-read-receipt" => bubble_read_receipt().into_any(),
        "bubble-error-details" => bubble_error_details().into_any(),
        _ => ().into_any(),
    }
}

// <bubble-tone-variants>
fn bubble_tone_variants() -> impl IntoView {
    view! {
        <BubbleGroup class="w-full max-w-sm gap-3">
            <Bubble variant=BubbleVariant::Outgoing align=BubbleAlign::End>"I’ll review the floor plan."</Bubble>
            <Bubble variant=BubbleVariant::Secondary>"The plan is ready."</Bubble>
            <Bubble>"The next review is tomorrow."</Bubble>
            <Bubble variant=BubbleVariant::Tinted align=BubbleAlign::End>"I’ve added it to the agenda."</Bubble>
            <Bubble variant=BubbleVariant::Plain>"Shared with the planning team."</Bubble>
            <Bubble variant=BubbleVariant::Destructive align=BubbleAlign::End>"Couldn’t send the revision."</Bubble>
            <Bubble variant=BubbleVariant::Ghost>
                <strong>"Review summary"</strong>
                <p>"The north entrance is ready. Add the access notes to the shared floor plan."</p>
            </Bubble>
        </BubbleGroup>
    }
}
// </bubble-tone-variants>

// <bubble-start-and-end>
fn bubble_start_and_end() -> impl IntoView {
    view! {
        <BubbleGroup class="w-full max-w-sm gap-3">
            <Bubble align=BubbleAlign::Start>"Can we move the walkthrough to noon?"</Bubble>
            <Bubble variant=BubbleVariant::Plain align=BubbleAlign::End>"Noon works for me."</Bubble>
        </BubbleGroup>
    }
}
// </bubble-start-and-end>

// <bubble-grouped-replies>
fn bubble_grouped_replies() -> impl IntoView {
    view! {
        <BubbleGroup class="w-full max-w-sm">
            <Bubble position=BubblePosition::First>"The front desk has our names."</Bubble>
            <Bubble position=BubblePosition::Middle>"Use the north entrance."</Bubble>
            <Bubble position=BubblePosition::Last>"I’ll meet you in the lobby."</Bubble>
        </BubbleGroup>
    }
}
// </bubble-grouped-replies>

// <bubble-link-and-action>
fn bubble_link_and_action() -> impl IntoView {
    let confirmed = RwSignal::new(false);
    view! {
        <BubbleGroup class="w-full max-w-sm gap-2">
            <Bubble href="/attachment">"Browse attachment controls"</Bubble>
            <Bubble variant=BubbleVariant::Outgoing on_activate=move |()| confirmed.set(true)>"Confirm the walkthrough"</Bubble>
            <p role="status" class="text-xs text-muted-foreground">
                {move || confirmed.get().then_some("Walkthrough confirmed.")}
            </p>
        </BubbleGroup>
    }
}
// </bubble-link-and-action>

// <bubble-reaction-placement>
fn bubble_reaction_placement() -> impl IntoView {
    let confirmed = RwSignal::new(false);
    view! {
        <BubbleGroup class="w-full max-w-sm gap-9 py-4">
            <Bubble>
                "The plan is approved."
                <BubbleReactions side=BubbleReactionSide::Bottom align=BubbleAlign::Start>
                    <BubbleReaction emoji="👍" label="Thumbs up for the plan" count=4_usize />
                </BubbleReactions>
            </Bubble>
            <Bubble variant=BubbleVariant::Outgoing align=BubbleAlign::End>
                "I’ve sent the latest drawings."
                <BubbleReactions side=BubbleReactionSide::Top>
                    <BubbleReaction emoji="🎉" label="Celebrate the update" count=2_usize />
                </BubbleReactions>
            </Bubble>
            <Bubble variant=BubbleVariant::Tinted>
                "Ready to share the drawings with the team?"
                <BubbleReactions side=BubbleReactionSide::Bottom label="Sharing controls">
                    <BubbleReaction emoji="👀" label="Watching for the shared drawings" count=1_usize />
                    <Button size=Size::Xs variant=Variant::Outline on:click=move |_| confirmed.set(true)>
                        "Confirm"
                    </Button>
                </BubbleReactions>
            </Bubble>
            <p role="status" class="min-h-lh text-xs text-muted-foreground">
                {move || confirmed.get().then_some("The drawings are ready to share.")}
            </p>
        </BubbleGroup>
    }
}
// </bubble-reaction-placement>

// <bubble-show-more>
fn bubble_show_more() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Bubble variant=BubbleVariant::Plain class="w-full max-w-sm">
            <Collapsible open=open class="grid gap-2">
                <p>"Start the visit at the north entrance."</p>
                <CollapsibleContent>
                    <ul class="list-inside list-disc space-y-1">
                        <li>"Check for step-free access."</li>
                        <li>"Photograph the stairwell."</li>
                        <li>"Confirm the room dimensions."</li>
                    </ul>
                </CollapsibleContent>
                <CollapsibleTrigger variant=Variant::Link size=Size::Xs class="justify-self-start px-0">
                    {move || if open.get() { "Show less" } else { "Show more" }}
                    <span class="inline-flex group-data-open/collapsible:rotate-180"><Icon d=crate::icons::CHEVRON_DOWN /></span>
                </CollapsibleTrigger>
            </Collapsible>
        </Bubble>
    }
}
// </bubble-show-more>

// <bubble-read-receipt>
fn bubble_read_receipt() -> impl IntoView {
    view! {
        <BubbleGroup class="w-full max-w-sm gap-3 pb-3">
            <Bubble>"Is the agenda ready?"</Bubble>
            <Bubble variant=BubbleVariant::Outgoing align=BubbleAlign::End>
                "The agenda is in your inbox."
                <BubbleReactions side=BubbleReactionSide::Bottom label="Delivery status">
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Outline size=Size::IconXs class="bg-background text-foreground">
                            <Icon d=crate::icons::CHECK />
                            <span class="sr-only">"Read receipt"</span>
                        </TooltipTrigger>
                        <TooltipContent>"Read at 2:41 pm"</TooltipContent>
                    </Tooltip>
                </BubbleReactions>
            </Bubble>
        </BubbleGroup>
    }
}
// </bubble-read-receipt>

// <bubble-error-details>
fn bubble_error_details() -> impl IntoView {
    view! {
        <BubbleGroup class="w-full max-w-sm gap-3 pb-3">
            <Bubble variant=BubbleVariant::Outgoing align=BubbleAlign::End>"Sending the revised plan."</Bubble>
            <Bubble variant=BubbleVariant::Destructive>
                "Couldn’t send the plan."
                <BubbleReactions side=BubbleReactionSide::Bottom label="Delivery details">
                    <Popover>
                        <PopoverTrigger size=Size::IconXs class="bg-background text-foreground">
                            <Icon d=crate::icons::INFO />
                            <span class="sr-only">"Show error details"</span>
                        </PopoverTrigger>
                        <PopoverContent>
                            <PopoverHeader>
                                <PopoverTitle>"The upload failed"</PopoverTitle>
                                <PopoverDescription>"The connection dropped before the upload finished."</PopoverDescription>
                            </PopoverHeader>
                            <PopoverClose variant=Variant::Ghost size=Size::Sm>"Dismiss"</PopoverClose>
                        </PopoverContent>
                    </Popover>
                </BubbleReactions>
            </Bubble>
        </BubbleGroup>
    }
}
// </bubble-error-details>

// <bubble-replies-reactions>
// <hero>
fn example() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <Bubble position=BubblePosition::First>"The room is booked for Friday."</Bubble>
            <Bubble position=BubblePosition::Last summary="See the room details">
                <BubbleQuote>"Booking confirmation"</BubbleQuote>
                "Room 204, Friday from 2 to 4 pm."
            </Bubble>
            <div class="grid justify-items-end gap-1.5">
                <Bubble variant=BubbleVariant::Outgoing>"Great, I’ll bring the samples."</Bubble>
                <BubbleReactions>
                <BubbleReaction emoji="👍" label="Thumbs up" count=2_usize />
                <BubbleReaction emoji="🎉" label="Celebrate" count=1_usize />
                </BubbleReactions>
            </div>
        </div>
    }
}
// </hero>
// </bubble-replies-reactions>
