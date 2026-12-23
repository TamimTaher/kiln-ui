use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, CHECK, COPY, ELLIPSIS, EYE_OFF, SEARCH};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::clipboard::*;
use crate::ui::field::*;
use crate::ui::input_group::*;
use crate::ui::dropdown_menu::*;
use crate::ui::popover::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "input-group",
    group: "Inputs",
    title: "Input Group",
    icon: crate::icons::NAV_INPUT_GROUP,
    summary: "An icon, a prefix, a unit or a button inside the same border as an input or a textarea.",
    intro: "Input Group puts an icon, a fixed piece of text or a small button inside the same border as an input or a textarea: a search icon, a `https://` prefix, a currency code, a copy button. The pieces read as one control, and clicking an icon or a prefix focuses the input. To join full-size buttons to the side of a field, use a Button Group. For a field with nothing inside its border, a plain Input is enough.",
    file: "src/ui/input_group.rs",
    source: include_str!("../ui/input_group.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupInput};

view! {
    <InputGroup>
        <InputGroupInput attr:aria-label="Search" attr:placeholder="Search..." />
        <InputGroupAddon>
            <Icon d=SEARCH />
        </InputGroupAddon>
        <InputGroupAddon align=AddonAlign::InlineEnd>"12 results"</InputGroupAddon>
    </InputGroup>
}

// Each addon sits where its `align` puts it, at the start unless you say
// otherwise, whatever its place in the markup."#,
    a11y: "InputGroup is a `div` with `role=\"group\"`, and the input inside it is a native `<input>` or `<textarea>` that needs a name of its own: a `FieldLabel` pointed at it, or `attr:aria-label`. An addon's text is not part of that name. Icons are decoration and hidden from screen readers; a button that holds only an icon needs `attr:aria-label`. Clicking an addon anywhere but on a button focuses the input, which helps the pointer only. Keyboard focus moves through the input and the addon buttons in markup order, which `align` doesn't change.",
    keys: &[("Tab", "Moves through the input and any addon buttons, in markup order.")],
    demos: &[
        ("inline_start", "Inline start", "A search field with a magnifier in front of the text. `AddonAlign::InlineStart` puts the addon at the start of the row, which is also where it goes when you leave `align` out. Start is a logical side, so on a right-to-left page the icon moves to the right."),
        ("inline_end", "Inline end", "A password field with an eye-off icon at the end of the box, placed there by `AddonAlign::InlineEnd`. The icon here only decorates; to show the password when it's pressed, use Password Input, which has the toggle built in."),
        ("block_start", "Block start", "Two headers inside the border, set with `AddonAlign::BlockStart`: a Full Name caption over a one-line input, and a script.js file bar with a copy button over a code textarea. A block addon spans the full width, and the group grows taller to hold it."),
        ("block_end", "Block end", "Two footers, set with `AddonAlign::BlockEnd`: USD under an amount, and a character count with a Post button under a comment box. The count follows the textarea's length."),
        ("icon", "Icon", "Four fields with icons: a search, an email, a card number between a card icon and a check, and a card number with a star and an info icon at the end. Every icon is decoration, so each input carries an `attr:aria-label` that says in words what its icon shows."),
        ("text", "Text", "Fixed text that frames the value without being typed: `$` and `USD` around an amount, `https://` and `.com` around a domain, an `@company.com` suffix, and a characters-left note under a textarea. The value holds only what was typed."),
        ("button", "Button", "Three fields with buttons in their addons. A read-only URL ends in a copy button that turns into a check, a rounded field opens a popover from an info button and toggles a star, and a search field ends in a Search button. `InputGroupButton` never submits a form by accident."),
        ("kbd", "Kbd", "A search field with a magnifier at the start and a `⌘K` hint at the end. The hint is plain text, so clicking it focuses the input like any other addon. The group doesn't listen for the shortcut, so bind it yourself."),
        ("dropdown", "Dropdown", "A file name field ends in a more-actions button that opens a Dropdown Menu of Settings, Copy path and Open location. The trigger is a button, so pressing it opens its menu without pulling focus into the input."),
        ("spinner", "Spinner", "Fields in a busy state: a spinner at the end, one at the start, and one beside a Saving status. Each spinner is wrapped in `role=\"status\"` named Loading, so the busy state is read out."),
        ("textarea", "Textarea", "A code editor shape: a file bar above a monospace textarea and a status line with a Run button below it, all inside one border. `InputGroupTextarea` grows with its text."),
        ("custom_input", "Custom control", "Use a growing textarea with the input group focus ring, a live character count, and a submit button in the footer."),
        ("rtl", "RTL", "Search, busy and currency inputs plus a comment box in Arabic or Hebrew. Inline addons follow the reading direction and the comment toolbar stays below the text."),
    ],
    demo_source: include_str!("input_group.rs"),
    render,
    api: &[
        ("InputGroup", &[("class", "String", "\"\"", "Extra classes for the box, such as a width.")]),
        ("InputGroupInput", &[("class", "String", "\"\"", "Extra classes. Set attributes with `attr:`.")]),
        ("InputGroupTextarea", &[("class", "String", "\"\"", "Extra classes, such as `font-mono` or `min-h-48`.")]),
        (
            "InputGroupAddon",
            &[
                ("align", "AddonAlign", "InlineStart", "`InlineStart`, `InlineEnd`, `BlockStart` or `BlockEnd`."),
                ("class", "String", "\"\"", "Extra classes, such as `border-t` for a footer line."),
            ],
        ),
        ("InputGroupText", &[("children", "Children", "required", "Fixed text, optionally with an icon.")]),
        (
            "InputGroupButton",
            &[
                ("variant", "Variant", "Variant::Ghost", "Any `Button` variant."),
                ("size", "Size", "Size::Xs", "Any `Button` size; `IconXs` for an icon alone."),
            ],
        ),
    ],
};

const MAIL: &str = "M4 6h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM3.5 7l8.5 6 8.5-6";
const CARD: &str = "M4 6h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM3 10h18M7 15h3";
const STAR: &str = "M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.7-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z";
const INFO: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 11v5M12 8h.01";
const FILE_CODE: &str = "M14 3H7a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V7zM14 3v4h4M10.5 12l-2 2 2 2M13.5 12l2 2-2 2";
const ENTER: &str = "M20 5v6a3 3 0 0 1-3 3H5M9 10l-4 4 4 4";

demos!(
    hero, inline_start, inline_end, block_start, block_end, icon, text, button, kbd, dropdown,
    spinner, textarea, custom_input, rtl,
);

// <custom_input>
fn custom_input() -> impl IntoView {
    let length = RwSignal::new(0usize);
    let submitted = RwSignal::new(false);
    view! {
        <form class="w-full max-w-sm" on:submit=move |event| {
            event.prevent_default();
            submitted.set(true);
        }>
            <InputGroup>
                <textarea data-slot="input-group-control" rows="2" required aria-label="Release notes" placeholder="Describe the change"
                    class="field-sizing-content order-2 min-h-16 w-full flex-1 basis-full resize-y bg-transparent px-3 py-2 text-sm outline-none"
                    on:input=move |event| {
                        length.set(event_target_value(&event).chars().count());
                        submitted.set(false);
                    }
                ></textarea>
                <InputGroupAddon align=AddonAlign::BlockEnd>
                    <InputGroupText>{move || format!("{} characters", length.get())}</InputGroupText>
                    <InputGroupButton class="ms-auto" size=Size::Sm variant=Variant::Default attr:r#type="submit">
                        "Submit"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
            <p class="text-sm text-muted-foreground" role="status">{move || submitted.get().then_some("Release notes submitted.")}</p>
        </form>
    }
}
// </custom_input>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <InputGroup class="max-w-xs">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <InputGroupAddon>
                <Icon d=SEARCH />
            </InputGroupAddon>
            <InputGroupAddon align=AddonAlign::InlineEnd>"12 results"</InputGroupAddon>
        </InputGroup>
    }
}
// </hero>

// <inline_start>
fn inline_start() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="inline-start-input">"Input"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="inline-start-input" attr:r#type="search" attr:placeholder="Search..." />
                <InputGroupAddon align=AddonAlign::InlineStart>
                    <Icon d=SEARCH />
                </InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Icon positioned at the start."</FieldDescription>
        </Field>
    }
}
// </inline_start>

// <inline_end>
fn inline_end() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="inline-end-input">"Input"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="inline-end-input" attr:r#type="password" attr:placeholder="Enter password" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Icon d=EYE_OFF />
                </InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Icon positioned at the end."</FieldDescription>
        </Field>
    }
}
// </inline_end>

// <block_start>
fn block_start() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-sm">
            <Field>
                <FieldLabel html_for="block-start-input">"Input"</FieldLabel>
                <InputGroup>
                    <InputGroupInput attr:id="block-start-input" attr:placeholder="Enter your name" />
                    <InputGroupAddon align=AddonAlign::BlockStart>
                        <InputGroupText>"Full Name"</InputGroupText>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Header positioned above the input."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel html_for="block-start-textarea">"Textarea"</FieldLabel>
                <InputGroup>
                    <InputGroupTextarea
                        class="font-mono"
                        attr:id="block-start-textarea"
                        attr:placeholder="console.log('Hello, world!');"
                    />
                    <InputGroupAddon align=AddonAlign::BlockStart>
                        <InputGroupText class="font-mono font-medium">
                            <Icon d=FILE_CODE />
                            "script.js"
                        </InputGroupText>
                        <InputGroupButton size=Size::IconXs class="ms-auto" attr:aria-label="Copy">
                            <Icon d=COPY />
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Header positioned above the textarea."</FieldDescription>
            </Field>
        </FieldGroup>
    }
}
// </block_start>

// <block_end>
fn block_end() -> impl IntoView {
    let (length, set_length) = signal(0);
    view! {
        <FieldGroup class="max-w-sm">
            <Field>
                <FieldLabel html_for="block-end-input">"Input"</FieldLabel>
                <InputGroup>
                    <InputGroupInput attr:id="block-end-input" attr:placeholder="Enter amount" />
                    <InputGroupAddon align=AddonAlign::BlockEnd>
                        <InputGroupText>"USD"</InputGroupText>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Footer positioned below the input."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel html_for="block-end-textarea">"Textarea"</FieldLabel>
                <InputGroup>
                    <InputGroupTextarea
                        attr:id="block-end-textarea"
                        attr:maxlength="280"
                        attr:placeholder="Write a comment..."
                        on:input=move |ev| set_length.set(event_target_value(&ev).chars().count())
                    />
                    <InputGroupAddon align=AddonAlign::BlockEnd>
                        <InputGroupText>{move || format!("{}/280", length.get())}</InputGroupText>
                        <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">
                            "Post"
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Footer positioned below the textarea."</FieldDescription>
            </Field>
        </FieldGroup>
    }
}
// </block_end>

// <icon>
fn icon() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-6">
            <InputGroup>
                <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
                <InputGroupAddon>
                    <Icon d=SEARCH />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="email" attr:aria-label="Email" attr:placeholder="Enter your email" />
                <InputGroupAddon>
                    <Icon d=MAIL />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Card number" attr:placeholder="Card number" />
                <InputGroupAddon>
                    <Icon d=CARD />
                </InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Icon d=CHECK />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Card number" attr:placeholder="Card number" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Icon d=STAR />
                    <Icon d=INFO />
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </icon>

// <text>
fn text() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-6">
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"$"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:aria-label="Amount" attr:placeholder="0.00" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupText>"USD"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput class="ps-0.5!" attr:aria-label="Website" attr:placeholder="example.com" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupText>".com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Username" attr:placeholder="Enter your username" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupText>"@company.com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea attr:aria-label="Message" attr:placeholder="Enter your message" />
                <InputGroupAddon align=AddonAlign::BlockEnd>
                    <InputGroupText>"120 characters left"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </text>

// <button>
fn button() -> impl IntoView {
    const PROFILE_URL: &str = "https://example.com/kiln";
    let (copied, copy) = use_clipboard(Signal::stored(PROFILE_URL.to_string()), 2000, None);
    let (favorite, set_favorite) = signal(false);
    view! {
        <div class="grid w-full max-w-sm gap-6">
            <InputGroup>
                <InputGroupInput attr:aria-label="Profile URL" attr:value=PROFILE_URL attr:readonly=true />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupButton
                        size=Size::IconXs
                        attr:aria-label=move || if copied.get() { "Copied" } else { "Copy" }
                        on:click=move |_| copy()
                    >
                        {move || view! { <Icon d=if copied.get() { CHECK } else { COPY } /> }}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup class="[--radius:9999rem]">
                <InputGroupAddon>
                    <PopoverButton
                        label="Your connection is not secure"
                        variant=Variant::Ghost
                        size=Size::IconXs
                        class="w-64 p-3"
                        trigger=|| view! { <Icon d=INFO /> }
                    >
                        <p class="font-medium">"Your connection is not secure."</p>
                        <p class="mt-1 text-muted-foreground">
                            "Don't enter personal information on this site."
                        </p>
                    </PopoverButton>
                </InputGroupAddon>
                <InputGroupAddon class="ps-1.5 text-muted-foreground">"https://"</InputGroupAddon>
                <InputGroupInput class="ps-0!" attr:aria-label="Website" attr:placeholder="example.com" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupButton
                        size=Size::IconXs
                        class="aria-pressed:text-amber-500 aria-pressed:[&_path]:fill-current"
                        attr:aria-label="Favorite"
                        attr:aria-pressed=move || favorite.get().to_string()
                        on:click=move |_| set_favorite.update(|on| *on = !*on)
                    >
                        <Icon d=STAR />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Type to search..." />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupButton variant=Variant::Secondary>"Search"</InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </button>

// <kbd>
fn kbd() -> impl IntoView {
    use crate::ui::kbd::Kbd;

    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <InputGroupAddon>
                <Icon d=SEARCH />
            </InputGroupAddon>
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <Kbd>"⌘K"</Kbd>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </kbd>

// <dropdown>
fn dropdown() -> impl IntoView {
    view! {
        <InputGroup class="max-w-sm">
            <InputGroupInput attr:aria-label="File name" attr:placeholder="Enter file name" />
            <InputGroupAddon align=AddonAlign::InlineEnd>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconXs attr:aria-label="More">
                        <Icon d=ELLIPSIS />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-44">
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                        <DropdownMenuItem>"Copy path"</DropdownMenuItem>
                        <DropdownMenuItem>"Open location"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </dropdown>

// <spinner>
fn spinner() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Searching..." />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <span role="status" aria-label="Loading">
                        <Spinner />
                    </span>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Processing" attr:placeholder="Processing..." />
                <InputGroupAddon>
                    <span role="status" aria-label="Loading">
                        <Spinner />
                    </span>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label="Saving changes" attr:placeholder="Saving changes..." />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <span role="status" class="flex items-center gap-2">
                        "Saving..."
                        <Spinner />
                    </span>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </spinner>

// <textarea>
fn textarea() -> impl IntoView {
    view! {
        <InputGroup class="max-w-md">
            <InputGroupTextarea
                class="min-h-48 font-mono"
                attr:aria-label="Code"
                attr:placeholder="console.log('Hello, world!');"
            />
            <InputGroupAddon align=AddonAlign::BlockStart class="border-b border-border pb-2">
                <InputGroupText class="font-mono font-medium">
                    <Icon d=FILE_CODE />
                    "script.js"
                </InputGroupText>
                <InputGroupButton size=Size::IconXs class="ms-auto" attr:aria-label="Copy">
                    <Icon d=COPY />
                </InputGroupButton>
            </InputGroupAddon>
            <InputGroupAddon align=AddonAlign::BlockEnd class="border-t border-border pt-2">
                <InputGroupText>"Line 1, Column 1"</InputGroupText>
                <InputGroupButton variant=Variant::Default size=Size::Sm class="ms-auto">
                    "Run"
                    <Icon d=ENTER />
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    }
}
// </textarea>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let comment = RwSignal::new(String::new());
    let posted = RwSignal::new(false);
    view! {
        <div dir="rtl" lang=lang.code() class="grid w-full max-w-sm gap-6">
            <InputGroup>
                <InputGroupInput attr:r#type="search" attr:aria-label=lang.text("بحث", "חיפוש")
                    attr:placeholder=lang.text("بحث...", "חיפוש...") />
                <InputGroupAddon>
                    <Icon d=SEARCH />
                </InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd>{lang.text("١٢ نتيجة", "12 תוצאות")}</InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label=lang.text("جاري البحث", "מתבצע חיפוש")
                    attr:placeholder=lang.text("جاري البحث...", "מתבצע חיפוש...") />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <span role="status" aria-label=lang.text("جاري التحميل", "בטעינה")>
                        <Spinner />
                    </span>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput attr:aria-label=lang.text("حفظ التغييرات", "שמירת שינויים")
                    attr:placeholder=lang.text("جاري حفظ التغييرات...", "השינויים נשמרים...") />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupText>{lang.text("جاري الحفظ", "בשמירה")}</InputGroupText>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"$"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:aria-label=lang.text("المبلغ", "סכום") attr:inputmode="decimal" attr:placeholder="0.00" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupText>{lang.text("دولار", "דולר")}</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <Field>
                <FieldLabel html_for="rtl-input-group-comment">{lang.text("تعليق", "תגובה")}</FieldLabel>
                <InputGroup>
                    <InputGroupTextarea attr:id="rtl-input-group-comment" attr:maxlength="280"
                        attr:aria-describedby="rtl-input-group-comment-hint"
                        attr:placeholder=lang.text("اكتب تعليقًا...", "כתבו תגובה...")
                        prop:value=move || comment.get() on:input=move |event| {
                            comment.set(event_target_value(&event));
                            posted.set(false);
                        } />
                    <InputGroupAddon align=AddonAlign::BlockEnd>
                        <InputGroupText>
                            <bdi dir="ltr">{move || format!("{}/280", comment.with(|text| text.encode_utf16().count()))}</bdi>
                        </InputGroupText>
                        <Button size=Size::Sm class="ms-auto"
                            disabled=Signal::derive(move || comment.with(|text| text.trim().is_empty()))
                            on:click=move |_| {
                                comment.set(String::new());
                                posted.set(true);
                            }>
                            {lang.text("نشر", "פרסום")}
                        </Button>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription id="rtl-input-group-comment-hint">
                    {lang.text("يمكنك كتابة ما يصل إلى 280 حرفًا.", "אפשר להזין עד 280 תווים.")}
                </FieldDescription>
                <p role="status" class="text-sm text-muted-foreground">
                    {move || if posted.get() { lang.text("تمت معاينة نشر التعليق.", "פרסום התגובה הוצג בתצוגה מקדימה.") } else { "" }}
                </p>
            </Field>
        </div>
    }
}
// </rtl>
