//! Examples of Input Group: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_UP, BOLD, CHECK, CHEVRON_DOWN, CIRCLE_HELP, COPY, CORNER_DOWN_LEFT, CREDIT_CARD, ELLIPSIS, EYE, EYE_OFF, FILE_CODE, HEART, INFO, ITALIC, KEY, LINK, LIST, LOCK, MAIL, MIC, PAPERCLIP, PHONE, REFRESH, SEARCH, SEND, SHIELD, SMILE, SPARKLES, UNDERLINE, WAND};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::clipboard::CopyButton;
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::field::FieldLabel;
use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, InputGroupText, InputGroupTextarea};
use crate::ui::spinner::Spinner;
use crate::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "input-group",
    title: "Input Group",
    summary: "A field with things inside its frame: icons, prefixes and suffixes, buttons, menus, tooltips, spinners and counters, around an input or a textarea, up to a whole chat or prompt box.",
    examples: &[
        ("input-group-ai-prompt-input", "AI Prompt Input", "AI", "A prompt box: a textarea with a row under it holding a model menu, how much of the context is used, and a send button that is off while the box is empty."),
        ("input-group-ai-with-attachments", "AI with Attachments", "AI", "A prompt box with a menu for attaching things, the model's name, and a send button."),
        ("input-group-ai-with-voice", "AI with Voice", "AI", "A prompt box with buttons to attach and to dictate, a model menu, and a send button."),
        ("input-group-animated-icon-spinner", "Animated Icon Spinner", "Spinner", "A field that is refreshing: disabled, with a spinner at the start and a word of patience at the end."),
        ("input-group-api-key-info", "API Key Info", "Tooltip", "A masked key with an info button whose tooltip says where to find it."),
        ("input-group-block-labels", "Block Labels", "Label", "An input and a textarea whose labels sit in a header row inside the frame."),
        ("input-group-character-counter-text", "Character Counter", "Text", "A one-line field with a count at its end that follows what you type, capped at 280."),
        ("input-group-character-counter-textarea", "Character Counter", "Textarea", "A textarea with a count in a footer row, capped at 500."),
        ("input-group-chat-input", "Chat Input", "Textarea", "A chat box: a textarea over a footer with an emoji button, a count, and a filled Send."),
        ("input-group-code-editor", "Code Editor", "Textarea", "A code box: the file's name and a refresh button above the text, the cursor's position and Run below it."),
        ("input-group-contact-fields-with-icons", "Contact Fields with Icons", "Icons", "An email field and a phone field, each with an icon at its start and the right keyboard on a phone."),
        ("input-group-copy-button", "Copy Button", "Buttons", "A read-only link with a button at its end that copies it, then shows a check for two seconds."),
        ("input-group-currency-input", "Currency Input", "Text", "Two amounts, each with its symbol before the number and its code after."),
        ("input-group-dropdown-actions", "Dropdown Actions", "Dropdown", "A file name with a quiet More button at its end that opens three actions."),
        ("input-group-dual-icons", "Dual Icons", "Icons", "Two fields with an icon at each end: a card number, and a password."),
        ("input-group-email-with-domain", "Email with Domain", "Text", "A username with the domain fixed after it, so only the part before the @ is typed."),
        ("input-group-help-tooltips", "Help Tooltips", "Tooltip", "An email field with a help button whose tooltip is a reassurance."),
        ("input-group-inline-labels", "Inline Labels", "Label", "Prefixes that are the fields' labels: an @ before a username, and a $ before a price."),
        ("input-group-label-with-counter", "Label with Counter", "Label", "A header row inside the frame with the label at one end and a count at the other, capped at 60."),
        ("input-group-label-with-tooltip", "Label with Tooltip", "Label", "A header row with the label and, at its end, an info button about what the address is used for."),
        ("input-group-loading-states", "Loading States", "Spinner", "Two disabled fields that are busy: one with its spinner at the end, one at the start."),
        ("input-group-multiple-action-buttons", "Multiple Action Buttons", "Buttons", "A read-only link with two buttons at its end: info, and a favorite that fills its heart when pressed."),
        ("input-group-multiple-icons", "Multiple Icons", "Icons", "Fields with more than one icon. Here they are decoration; see Password Actions for an eye that works."),
        ("input-group-password-actions", "Password Actions", "Buttons", "A password with two buttons at its end: one shows or hides it, one stands for a generator."),
        ("input-group-password-requirements", "Password Requirements", "Tooltip", "A password and its confirmation, each with an info button that states its rule."),
        ("input-group-rich-text-toolbar", "Rich Text Toolbar", "Textarea", "A textarea with five formatting buttons in a toolbar above it."),
        ("input-group-search-button", "Search Button", "Buttons", "A search field with a labeled button at its end, for a search that runs when you ask."),
        ("input-group-search-filters", "Search Filters", "Dropdown", "A product search with a category menu at its end."),
        ("input-group-search-with-icon", "Search with Icon", "Icons", "A search field with a magnifier at its start. Pressing the icon puts the caret in the field."),
        ("input-group-simple-ai-prompt", "Simple AI Prompt", "AI", "A prompt box with an enhance button, a count against 4000, and a round send button."),
        ("input-group-spinner-with-text", "Spinner with Text", "Spinner", "A disabled field with a word and a spinner together at its end."),
        ("input-group-textarea-loading", "Textarea Loading", "Spinner", "A disabled textarea with a spinner in its footer, and a disabled file field with one at its end."),
        ("input-group-textarea-with-actions", "Textarea with Actions", "Custom", "A textarea with a Submit button at the end of a row under it."),
        ("input-group-textarea-with-counter", "Textarea with Counter", "Custom", "A textarea with a count and a Post button in its footer, capped at 500."),
        ("input-group-textarea-with-dropdown", "Textarea with Dropdown", "Dropdown", "A textarea whose footer has a menu for the format and a Send button."),
        ("input-group-textarea-with-label", "Textarea with Label", "Custom", "A comment box: the label in a header, the text, and a button in a footer."),
        ("input-group-textarea-with-toolbar", "Textarea with Toolbar", "Custom", "Three formatting buttons above a textarea, and Submit below it."),
        ("input-group-url-builder", "URL Builder", "Text", "A domain between a fixed scheme and a fixed ending, so only the name is typed."),
        ("input-group-url-builder-with-dropdown", "URL Builder with Dropdown", "Dropdown", "Two address fields: one with a menu for the scheme before it, one with a menu for the ending after it."),
    ],
    source: include_str!("input_group.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "input-group-ai-prompt-input" => input_group_ai_prompt_input().into_any(),
        "input-group-ai-with-attachments" => input_group_ai_with_attachments().into_any(),
        "input-group-ai-with-voice" => input_group_ai_with_voice().into_any(),
        "input-group-animated-icon-spinner" => input_group_animated_icon_spinner().into_any(),
        "input-group-api-key-info" => input_group_api_key_info().into_any(),
        "input-group-block-labels" => input_group_block_labels().into_any(),
        "input-group-character-counter-text" => input_group_character_counter_text().into_any(),
        "input-group-character-counter-textarea" => input_group_character_counter_textarea().into_any(),
        "input-group-chat-input" => input_group_chat_input().into_any(),
        "input-group-code-editor" => input_group_code_editor().into_any(),
        "input-group-contact-fields-with-icons" => input_group_contact_fields_with_icons().into_any(),
        "input-group-copy-button" => input_group_copy_button().into_any(),
        "input-group-currency-input" => input_group_currency_input().into_any(),
        "input-group-dropdown-actions" => input_group_dropdown_actions().into_any(),
        "input-group-dual-icons" => input_group_dual_icons().into_any(),
        "input-group-email-with-domain" => input_group_email_with_domain().into_any(),
        "input-group-help-tooltips" => input_group_help_tooltips().into_any(),
        "input-group-inline-labels" => input_group_inline_labels().into_any(),
        "input-group-label-with-counter" => input_group_label_with_counter().into_any(),
        "input-group-label-with-tooltip" => input_group_label_with_tooltip().into_any(),
        "input-group-loading-states" => input_group_loading_states().into_any(),
        "input-group-multiple-action-buttons" => input_group_multiple_action_buttons().into_any(),
        "input-group-multiple-icons" => input_group_multiple_icons().into_any(),
        "input-group-password-actions" => input_group_password_actions().into_any(),
        "input-group-password-requirements" => input_group_password_requirements().into_any(),
        "input-group-rich-text-toolbar" => input_group_rich_text_toolbar().into_any(),
        "input-group-search-button" => input_group_search_button().into_any(),
        "input-group-search-filters" => input_group_search_filters().into_any(),
        "input-group-search-with-icon" => input_group_search_with_icon().into_any(),
        "input-group-simple-ai-prompt" => input_group_simple_ai_prompt().into_any(),
        "input-group-spinner-with-text" => input_group_spinner_with_text().into_any(),
        "input-group-textarea-loading" => input_group_textarea_loading().into_any(),
        "input-group-textarea-with-actions" => input_group_textarea_with_actions().into_any(),
        "input-group-textarea-with-counter" => input_group_textarea_with_counter().into_any(),
        "input-group-textarea-with-dropdown" => input_group_textarea_with_dropdown().into_any(),
        "input-group-textarea-with-label" => input_group_textarea_with_label().into_any(),
        "input-group-textarea-with-toolbar" => input_group_textarea_with_toolbar().into_any(),
        "input-group-url-builder" => input_group_url_builder().into_any(),
        "input-group-url-builder-with-dropdown" => input_group_url_builder_with_dropdown().into_any(),
        _ => ().into_any(),
    }
}

// <input-group-ai-prompt-input>
fn input_group_ai_prompt_input() -> impl IntoView {
    let empty = RwSignal::new(true);
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Prompt" attr:placeholder="Ask, search or chat..." on:input=move |ev| empty.set(event_target_value(&ev).trim().is_empty()) />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs>"Auto"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Auto"</DropdownMenuItem>
                        <DropdownMenuItem>"Agent"</DropdownMenuItem>
                        <DropdownMenuItem>"Manual"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
                <InputGroupText class="ms-auto">"52% used"</InputGroupText>
                <Button size=Size::IconXs class="rounded-full" attr:aria-label="Send" disabled=empty><Icon d=ARROW_UP /></Button>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-ai-prompt-input>

// <input-group-ai-with-attachments>
fn input_group_ai_with_attachments() -> impl IntoView {
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Prompt" attr:placeholder="Describe what you'd like to build..." />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs attr:aria-label="Attach"><Icon d=PAPERCLIP /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Upload a file"</DropdownMenuItem>
                        <DropdownMenuItem>"Add an image"</DropdownMenuItem>
                        <DropdownMenuItem>"Paste a link"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
                <InputGroupText>"GPT-4"</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::IconXs class="ms-auto rounded-full" attr:aria-label="Send"><Icon d=ARROW_UP /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-ai-with-attachments>

// <input-group-ai-with-voice>
fn input_group_ai_with_voice() -> impl IntoView {
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Prompt" attr:placeholder="Ask anything..." />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton size=Size::IconXs attr:aria-label="Attach"><Icon d=PAPERCLIP /></InputGroupButton>
                <InputGroupButton size=Size::IconXs attr:aria-label="Dictate"><Icon d=MIC /></InputGroupButton>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs>"Claude"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Claude"</DropdownMenuItem>
                        <DropdownMenuItem>"GPT-4"</DropdownMenuItem>
                        <DropdownMenuItem>"Gemini"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
                <InputGroupButton variant=Variant::Default size=Size::IconXs class="ms-auto rounded-full" attr:aria-label="Send"><Icon d=ARROW_UP /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-ai-with-voice>

// <input-group-animated-icon-spinner>
fn input_group_animated_icon_spinner() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Data" attr:disabled=true attr:placeholder="Refreshing data..." />
            <InputGroupAddon><span role="status" aria-label="Loading"><Spinner /></span></InputGroupAddon>
            <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText>"Please wait..."</InputGroupText></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-animated-icon-spinner>

// <input-group-api-key-info>
fn input_group_api_key_info() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="password" attr:aria-label="API key" attr:placeholder="sk-..." attr:autocomplete="off" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <Tooltip>
                    <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full" attr:aria-label="About the API key"><Icon d=INFO /></TooltipTrigger>
                    <TooltipContent>"You can find your API key in account settings."</TooltipContent>
                </Tooltip>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-api-key-info>

// <input-group-block-labels>
fn input_group_block_labels() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:id="block-name" attr:placeholder="Enter your name" />
                <InputGroupAddon align=AddonAlign::BlockStart><FieldLabel html_for="block-name">"Full Name"</FieldLabel></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea attr:id="block-bio" attr:placeholder="Tell us about yourself" />
                <InputGroupAddon align=AddonAlign::BlockStart><FieldLabel html_for="block-bio">"Bio"</FieldLabel></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-block-labels>

// <input-group-character-counter-text>
fn input_group_character_counter_text() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Tweet" attr:maxlength="280" attr:placeholder="What's happening?" on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText class="tabular-nums">{move || format!("{}/280", length.get())}</InputGroupText></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-character-counter-text>

// <input-group-character-counter-textarea>
fn input_group_character_counter_textarea() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:aria-label="Message" attr:maxlength="500" attr:placeholder="Enter your message" on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::BlockEnd><InputGroupText class="ms-auto tabular-nums">{move || format!("{}/500", length.get())}</InputGroupText></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-character-counter-textarea>

// <input-group-chat-input>
fn input_group_chat_input() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Message" attr:maxlength="2000" attr:placeholder="Type a message..." on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton size=Size::IconXs attr:aria-label="Add an emoji"><Icon d=SMILE /></InputGroupButton>
                <InputGroupText class="ms-auto tabular-nums">{move || format!("{}/2000", length.get())}</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::Sm>"Send"<Icon d=SEND /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-chat-input>

// <input-group-code-editor>
fn input_group_code_editor() -> impl IntoView {
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea class="min-h-40 font-mono" attr:aria-label="Code" attr:spellcheck="false" attr:placeholder="console.log('Hello, world!');" />
            <InputGroupAddon align=AddonAlign::BlockStart class="border-b border-border pb-2">
                <InputGroupText class="font-mono font-medium"><Icon d=FILE_CODE />"script.js"</InputGroupText>
                <InputGroupButton size=Size::IconXs class="ms-auto" attr:aria-label="Refresh"><Icon d=REFRESH /></InputGroupButton>
            </InputGroupAddon>
            <InputGroupAddon align=AddonAlign::BlockEnd class="border-t border-border pt-2">
                <InputGroupText>"Line 1, Column 1"</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Run"<Icon d=CORNER_DOWN_LEFT /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-code-editor>

// <input-group-contact-fields-with-icons>
fn input_group_contact_fields_with_icons() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:r#type="email" attr:aria-label="Email" attr:autocomplete="email" attr:placeholder="you@example.com" />
                <InputGroupAddon><Icon d=MAIL /></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="tel" attr:aria-label="Phone" attr:autocomplete="tel" attr:placeholder="+1 (555) 000-0000" />
                <InputGroupAddon><Icon d=PHONE /></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-contact-fields-with-icons>

// <input-group-copy-button>
fn input_group_copy_button() -> impl IntoView {
    const SHARE_URL: &str = "https://example.com/share/abc123";
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Link" attr:readonly=true attr:value=SHARE_URL />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <CopyButton value=SHARE_URL variant=Variant::Ghost size=Size::IconXs timeout_ms=2000 />
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-copy-button>

// <input-group-currency-input>
fn input_group_currency_input() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupAddon><InputGroupText>"$"</InputGroupText></InputGroupAddon>
                <InputGroupInput attr:aria-label="Amount in dollars" attr:inputmode="decimal" attr:placeholder="0.00" />
                <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText>"USD"</InputGroupText></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupAddon><InputGroupText>"€"</InputGroupText></InputGroupAddon>
                <InputGroupInput attr:aria-label="Amount in euros" attr:inputmode="decimal" attr:placeholder="0.00" />
                <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText>"EUR"</InputGroupText></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-currency-input>

// <input-group-dropdown-actions>
fn input_group_dropdown_actions() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="File name" attr:placeholder="Enter file name" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs attr:aria-label="More"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                        <DropdownMenuItem>"Copy path"</DropdownMenuItem>
                        <DropdownMenuItem>"Open location"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-dropdown-actions>

// <input-group-dual-icons>
fn input_group_dual_icons() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:aria-label="Card number" attr:inputmode="numeric" attr:autocomplete="cc-number" attr:placeholder="1234 5678 9012 3456" />
                <InputGroupAddon><Icon d=CREDIT_CARD /></InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd><Icon d=CHECK /></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="password" attr:aria-label="Password" attr:placeholder="Password" />
                <InputGroupAddon><Icon d=LOCK /></InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd><Icon d=SHIELD /></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-dual-icons>

// <input-group-email-with-domain>
fn input_group_email_with_domain() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Username" attr:placeholder="username" />
            <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText>"@vercel.com"</InputGroupText></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-email-with-domain>

// <input-group-help-tooltips>
fn input_group_help_tooltips() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="email" attr:aria-label="Email address" attr:placeholder="you@example.com" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <Tooltip>
                    <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full" attr:aria-label="Help"><Icon d=CIRCLE_HELP /></TooltipTrigger>
                    <TooltipContent>"We'll never share your email with anyone."</TooltipContent>
                </Tooltip>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-help-tooltips>

// <input-group-inline-labels>
fn input_group_inline_labels() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupAddon><FieldLabel html_for="inline-username" class="text-muted-foreground">"@"<span class="sr-only">"Username"</span></FieldLabel></InputGroupAddon>
                <InputGroupInput attr:id="inline-username" attr:placeholder="username" />
            </InputGroup>
            <InputGroup>
                <InputGroupAddon><FieldLabel html_for="inline-price" class="text-muted-foreground">"$"<span class="sr-only">"Price"</span></FieldLabel></InputGroupAddon>
                <InputGroupInput attr:id="inline-price" attr:inputmode="decimal" attr:placeholder="0.00" />
            </InputGroup>
        </div>
    }
}
// </input-group-inline-labels>

// <input-group-label-with-counter>
fn input_group_label_with_counter() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:id="counted-title" attr:maxlength="60" attr:placeholder="Enter a title" on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::BlockStart>
                <FieldLabel html_for="counted-title">"Title"</FieldLabel>
                <InputGroupText class="ms-auto tabular-nums">{move || format!("{}/60", length.get())}</InputGroupText>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-label-with-counter>

// <input-group-label-with-tooltip>
fn input_group_label_with_tooltip() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:id="tip-email" attr:r#type="email" attr:placeholder="you@example.com" />
            <InputGroupAddon align=AddonAlign::BlockStart>
                <FieldLabel html_for="tip-email">"Email"</FieldLabel>
                <span class="ms-auto flex">
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full" attr:aria-label="About this email"><Icon d=INFO /></TooltipTrigger>
                        <TooltipContent>"We send notifications to this address."</TooltipContent>
                    </Tooltip>
                </span>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-label-with-tooltip>

// <input-group-loading-states>
fn input_group_loading_states() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:disabled=true attr:placeholder="Searching..." />
                <InputGroupAddon align=AddonAlign::InlineEnd><span role="status" aria-label="Loading"><Spinner /></span></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Request" attr:disabled=true attr:placeholder="Processing..." />
                <InputGroupAddon><span role="status" aria-label="Loading"><Spinner /></span></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-loading-states>

// <input-group-multiple-action-buttons>
fn input_group_multiple_action_buttons() -> impl IntoView {
    let liked = RwSignal::new(false);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Repository" attr:readonly=true attr:value="https://github.com/kiln/ui" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <InputGroupButton size=Size::IconXs attr:aria-label="About this repository"><Icon d=INFO /></InputGroupButton>
                <InputGroupButton size=Size::IconXs attr:aria-label="Favorite" attr:aria-pressed=move || liked.get().to_string() on:click=move |_| liked.update(|liked| *liked = !*liked)>
                    <span class="flex" class=("[&_svg]:fill-current", move || liked.get())><Icon d=HEART /></span>
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-multiple-action-buttons>

// <input-group-multiple-icons>
fn input_group_multiple_icons() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:r#type="password" attr:aria-label="Password" attr:placeholder="Password" />
                <InputGroupAddon><Icon d=LOCK /></InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd><Icon d=EYE /><Icon d=CHECK /></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="password" attr:aria-label="API key" attr:placeholder="sk-..." attr:autocomplete="off" />
                <InputGroupAddon><Icon d=KEY /></InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd><Icon d=COPY /><Icon d=EYE /></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-multiple-icons>

// <input-group-password-actions>
fn input_group_password_actions() -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type=move || if shown.get() { "text" } else { "password" } attr:aria-label="Password" attr:autocomplete="new-password" attr:placeholder="Password" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <InputGroupButton size=Size::IconXs attr:aria-label=move || if shown.get() { "Hide password" } else { "Show password" } on:click=move |_| shown.update(|shown| *shown = !*shown)>
                    {move || if shown.get() { view! { <Icon d=EYE_OFF /> } } else { view! { <Icon d=EYE /> } }}
                </InputGroupButton>
                <InputGroupButton size=Size::IconXs attr:aria-label="Generate a password"><Icon d=WAND /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-password-actions>

// <input-group-password-requirements>
fn input_group_password_requirements() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:r#type="password" attr:aria-label="Password" attr:autocomplete="new-password" attr:placeholder="Password" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full" attr:aria-label="Password rule"><Icon d=INFO /></TooltipTrigger>
                        <TooltipContent>"At least 8 characters, with a number."</TooltipContent>
                    </Tooltip>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="password" attr:aria-label="Confirm password" attr:autocomplete="new-password" attr:placeholder="Confirm password" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full" attr:aria-label="Confirmation rule"><Icon d=INFO /></TooltipTrigger>
                        <TooltipContent>"Must match the password above."</TooltipContent>
                    </Tooltip>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-password-requirements>

// <input-group-rich-text-toolbar>
fn input_group_rich_text_toolbar() -> impl IntoView {
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Content" attr:placeholder="Write something..." />
            <InputGroupAddon align=AddonAlign::BlockStart class="border-b border-border pb-2">
                {[("Bold", BOLD), ("Italic", ITALIC), ("Underline", UNDERLINE), ("Link", LINK), ("List", LIST)]
                    .map(|(name, icon)| view! { <InputGroupButton size=Size::IconXs attr:aria-label=name><Icon d=icon /></InputGroupButton> })
                    .collect_view()}
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-rich-text-toolbar>

// <input-group-search-button>
fn input_group_search_button() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <InputGroupButton variant=Variant::Secondary>"Search"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-search-button>

// <input-group-search-filters>
fn input_group_search_filters() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search products" attr:placeholder="Search products..." />
            <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs>"Category"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"All Products"</DropdownMenuItem>
                        <DropdownMenuItem>"Electronics"</DropdownMenuItem>
                        <DropdownMenuItem>"Clothing"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-search-filters>

// <input-group-search-with-icon>
fn input_group_search_with_icon() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-search-with-icon>

// <input-group-simple-ai-prompt>
fn input_group_simple_ai_prompt() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea attr:aria-label="Prompt" attr:maxlength="4000" attr:placeholder="Ask anything..." on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton size=Size::IconXs attr:aria-label="Enhance the prompt"><Icon d=SPARKLES /></InputGroupButton>
                <InputGroupText class="ms-auto tabular-nums">{move || format!("{}/4000", length.get())}</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::IconXs class="rounded-full" attr:aria-label="Send"><Icon d=ARROW_UP /></InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-simple-ai-prompt>

// <input-group-spinner-with-text>
fn input_group_spinner_with_text() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="Changes" attr:disabled=true attr:placeholder="Saving changes..." />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <span role="status" class="flex items-center gap-2">"Saving..."<Spinner decorative=true /></span>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-spinner-with-text>

// <input-group-textarea-loading>
fn input_group_textarea_loading() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupTextarea attr:aria-label="Message" attr:disabled=true attr:placeholder="Generating a reply..." />
                <InputGroupAddon align=AddonAlign::BlockEnd><span role="status" class="flex items-center gap-2"><Spinner decorative=true />"Thinking..."</span></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="File" attr:disabled=true attr:placeholder="Uploading report.pdf..." />
                <InputGroupAddon align=AddonAlign::InlineEnd><span role="status" aria-label="Loading"><Spinner /></span></InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-textarea-loading>

// <input-group-textarea-with-actions>
fn input_group_textarea_with_actions() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:aria-label="Message" attr:placeholder="Enter your message" />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Submit"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-textarea-with-actions>

// <input-group-textarea-with-counter>
fn input_group_textarea_with_counter() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:aria-label="Message" attr:maxlength="500" attr:placeholder="What's on your mind?" on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupText class="tabular-nums">{move || format!("{}/500", length.get())}</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Post"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-textarea-with-counter>

// <input-group-textarea-with-dropdown>
fn input_group_textarea_with_dropdown() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:aria-label="Message" attr:placeholder="Write your message..." />
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs>"Format"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Plain Text"</DropdownMenuItem>
                        <DropdownMenuItem>"Markdown"</DropdownMenuItem>
                        <DropdownMenuItem>"HTML"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Send"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-textarea-with-dropdown>

// <input-group-textarea-with-label>
fn input_group_textarea_with_label() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:id="boxed-comment" attr:placeholder="Add your comment..." />
            <InputGroupAddon align=AddonAlign::BlockStart><FieldLabel html_for="boxed-comment">"Comment"</FieldLabel></InputGroupAddon>
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Post Comment"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-textarea-with-label>

// <input-group-textarea-with-toolbar>
fn input_group_textarea_with_toolbar() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupTextarea attr:aria-label="Content" attr:placeholder="Write something..." />
            <InputGroupAddon align=AddonAlign::BlockStart class="border-b border-border pb-2">
                {[("Bold", BOLD), ("Italic", ITALIC), ("Underline", UNDERLINE)]
                    .map(|(name, icon)| view! { <InputGroupButton size=Size::IconXs attr:aria-label=name><Icon d=icon /></InputGroupButton> })
                    .collect_view()}
            </InputGroupAddon>
            <InputGroupAddon align=AddonAlign::BlockEnd>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">"Submit"</InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-textarea-with-toolbar>

// <input-group-url-builder>
fn input_group_url_builder() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupAddon><InputGroupText>"https://"</InputGroupText></InputGroupAddon>
            <InputGroupInput class="ps-0.5!" attr:aria-label="Domain name" attr:placeholder="example" />
            <InputGroupAddon align=AddonAlign::InlineEnd><InputGroupText>".com"</InputGroupText></InputGroupAddon>
        </InputGroup>
    }
}
// </input-group-url-builder>

// <input-group-url-builder-with-dropdown>
fn input_group_url_builder_with_dropdown() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupAddon>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs attr:aria-label="Scheme">"https://"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                        <DropdownMenuContent class="w-44 max-w-full">
                            <DropdownMenuItem>"https://"</DropdownMenuItem>
                            <DropdownMenuItem>"http://"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput attr:aria-label="Domain" attr:placeholder="example.com" />
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Subdomain" attr:placeholder="subdomain" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost size=Size::Xs attr:aria-label="Ending">".com"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                        <DropdownMenuContent class="w-44 max-w-full">
                            <DropdownMenuItem>".com"</DropdownMenuItem>
                            <DropdownMenuItem>".org"</DropdownMenuItem>
                            <DropdownMenuItem>".dev"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input-group-url-builder-with-dropdown>
