use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, ALERT, ARCHIVE, ARROW_LEFT, ARROW_RIGHT, AUDIO_LINES, BOT, CALENDAR, CHECK, CHEVRON_DOWN, CLOCK, COPY, ELLIPSIS, LIST_FILTER, MAIL, MINUS, PLUS, SEARCH, SHARE, TAG, TRASH, USER_X, VOLUME_OFF};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::button_group::*;
use crate::ui::input::*;
use crate::ui::textarea::*;
use crate::ui::input_group::*;
use crate::ui::dropdown_menu::*;
use crate::ui::popover::*;
use crate::ui::select::*;
use crate::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const DOC: Doc = Doc {
    slug: "button-group",
    group: "Buttons",
    title: "Button Group",
    icon: crate::icons::NAV_GROUP,
    summary: "Joins related buttons into one bar with shared borders, in a row or a column.",
    intro: "The borders between neighbours merge and the inner corners go square, so the buttons read as one toolbar while each keeps its own action and its own tab stop. Nothing in the group stays selected: it is a row of actions, not a choice between options.",
    file: "src/ui/button_group.rs",
    source: include_str!("../ui/button_group.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::button::{Button, Variant};
use crate::ui::button_group::ButtonGroup;

view! {
    <ButtonGroup attr:aria-label="Message actions">
        <Button variant=Variant::Outline>"Reply"</Button>
        <Button variant=Variant::Outline>"Forward"</Button>
        <Button variant=Variant::Outline>"Archive"</Button>
    </ButtonGroup>
}"#,
    a11y: "The group is a `<div role=\"group\">` and handles no keys itself. A screen reader announces a group by its name, and it has none until you add `attr:aria-label`, so name any group whose buttons only make sense together. That name does not reach the buttons inside: an icon-only button still needs its own label.",
    keys: &[
        ("Tab", "Moves to the next button in the group, then out of it."),
        ("Shift + Tab", "Moves to the previous button."),
    ],
    demos: &[
        ("orientation", "Orientation", "Set `orientation` to `Orientation::Vertical` and the buttons stack, sharing their top and bottom borders. Good for a zoom pair docked to the edge of a map or canvas."),
        ("size", "Size", "Three groups, each with three outline buttons and a plus, at `Sm`, the default `Md` and `Lg`, with the plus at `IconSm`, `Icon` or `IconLg` to match. The group has no size of its own, so set `size` on every button inside. Mixed heights turn the shared border into steps."),
        ("nested", "Nested", "An outer group holding two inner ones: a plus button, then a message field with a voice icon at its end. Groups nested like this sit a small gap apart instead of sharing a border, which suits a composer or a toolbar of separate clusters."),
        ("separator", "Separator", "A separator draws a visible line between filled buttons. It crosses the group's row or column automatically, or you can set the line's orientation."),
        ("split", "Split", "A secondary button and a plus icon button with a separator between them: the classic split button. The labelled side is the main action and the icon is a related one beside it. Use it when the second action is common enough to deserve its own hit area."),
        ("input", "Input", "A search field and a search icon button in one group. The group gives a direct `Input` child the spare width, so once you widen the group, with `w-full` for instance, the field grows and the button keeps its own size. The field is named with `attr:aria-label`, since a placeholder is not a label."),
        ("text", "Text", "A website field with `https://` in a `ButtonGroupText` before it and a Save button after it. The text part joins the shared border like a button does, so the prefix reads as part of the field without being typed into it."),
        ("labeled_field", "Labeled field", "Give `ButtonGroupText` a `for_id` to label a joined input. Clicking the label focuses the field."),
        ("input_group", "Input group", "A rounded composer: a plus button in its own group, then a message field from `InputGroup` with a voice button at its end. Pressing voice sets `aria-pressed`, tints the button, disables the text field and swaps the placeholder. Setting `--radius` to `9999rem` on the outer group turns every corner into a pill."),
        ("dropdown", "Dropdown", "Follow is the main button, and the chevron beside it opens a `DropdownMenu` of conversation actions with a destructive Delete at the bottom. The chevron is still a button, so it takes the group's shared border. Use this split when one action is common and the rest are occasional."),
        ("select", "Select", "A currency `Select` and an amount field in an inner group, with a send button in a second group beside them. Nest it this way when the submit should sit a little apart from the fields it sends."),
        ("popover", "Popover", "The chevron opens a named popover aligned to the end of the group and focuses its task field."),
        ("rtl", "RTL", "Message actions in Arabic or Hebrew, including a menu with a nested label picker. The joined borders, arrow, and submenu follow the reading direction."),
    ],
    demo_source: include_str!("button_group.rs"),
    render,
    api: &[
        (
            "ButtonGroup",
            &[
                ("orientation", "Orientation", "Orientation::Horizontal", "`Horizontal` for a row, `Vertical` for a column."),
                ("class", "String", "\"\"", "Extra classes, such as `w-full` to stretch the group."),
                ("children", "Children", "required", "The buttons, separators or nested groups to join."),
            ],
        ),
        ("ButtonGroupSeparator", &[
            ("orientation", "Option<Orientation>", "None", "Direction of the divider. When omitted, the line crosses the immediate group."),
            ("class", "String", "\"\"", "Extra classes for the divider."),
        ]),
        ("ButtonGroupText", &[
            ("for_id", "Option<String>", "None", "Renders a label for the field with this id."),
            ("class", "String", "\"\"", "Extra classes for the text or label."),
            ("children", "Children", "required", "The text, optionally with an icon."),
        ]),
    ],
};

demos!(
    hero, orientation, size, nested, separator, split, input, text, labeled_field,
    input_group, dropdown, select, popover, rtl,
);

// <orientation>
fn orientation() -> impl IntoView {
    view! {
        <ButtonGroup orientation=Orientation::Vertical attr:aria-label="Zoom">
            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Zoom in">
                <Icon d=PLUS />
            </Button>
            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Zoom out">
                <Icon d=MINUS />
            </Button>
        </ButtonGroup>
    }
}
// </orientation>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start gap-8">
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Sm>"Small"</Button>
                <Button variant=Variant::Outline size=Size::Sm>"Button"</Button>
                <Button variant=Variant::Outline size=Size::Sm>"Group"</Button>
                <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add">
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline>"Default"</Button>
                <Button variant=Variant::Outline>"Button"</Button>
                <Button variant=Variant::Outline>"Group"</Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Add">
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Lg>"Large"</Button>
                <Button variant=Variant::Outline size=Size::Lg>"Button"</Button>
                <Button variant=Variant::Outline size=Size::Lg>"Group"</Button>
                <Button variant=Variant::Outline size=Size::IconLg attr:aria-label="Add">
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
        </div>
    }
}
// </size>

// <separator>
fn separator() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-5">
            <ButtonGroup attr:aria-label="Clipboard">
                <Button variant=Variant::Secondary size=Size::Sm>"Copy"</Button>
                <ButtonGroupSeparator />
                <Button variant=Variant::Secondary size=Size::Sm>"Paste"</Button>
            </ButtonGroup>
            <ButtonGroup orientation=Orientation::Vertical attr:aria-label="History">
                <Button variant=Variant::Secondary size=Size::Sm>"Undo"</Button>
                <ButtonGroupSeparator />
                <Button variant=Variant::Secondary size=Size::Sm>"Redo"</Button>
            </ButtonGroup>
        </div>
    }
}
// </separator>

// <split>
fn split() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=Variant::Secondary>"Button"</Button>
            <ButtonGroupSeparator />
            <Button variant=Variant::Secondary size=Size::Icon attr:aria-label="Add">
                <Icon d=PLUS />
            </Button>
        </ButtonGroup>
    }
}
// </split>

// <nested>
fn nested() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Add">
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <InputGroup>
                    <InputGroupInput attr:aria-label="Message" attr:placeholder="Send a message..." />
                    <InputGroupAddon align=AddonAlign::InlineEnd>
                        <Tooltip>
                            <TooltipTrigger attr:role="img" attr:aria-label="Voice mode">
                                <Icon d=AUDIO_LINES attr:class="size-4" />
                            </TooltipTrigger>
                            <TooltipContent>"Voice mode"</TooltipContent>
                        </Tooltip>
                    </InputGroupAddon>
                </InputGroup>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </nested>

// <rtl>
// Include demo: hero
fn rtl() -> impl IntoView {
    message_actions(Some(RtlLanguage::current()))
}
// </rtl>

// <hero>
fn hero() -> impl IntoView {
    message_actions(None)
}

fn message_actions(language: Option<RtlLanguage>) -> impl IntoView {
    let t = move |en, ar, he| language.map_or(en, |lang| lang.text(ar, he));
    let label = RwSignal::new("personal".to_string());
    let status = RwSignal::new("");
    let archive = t("Archive", "أرشفة", "העברה לארכיון");
    let snooze = t("Snooze", "تأجيل", "השהיה");
    let archived = t("Message archived.", "نُقلت الرسالة إلى الأرشيف.", "ההודעה הועברה לארכיון.");
    let postponed = t("Message snoozed.", "تم تأجيل الرسالة.", "ההודעה הושהתה.");
    view! {
        <div dir=if language.is_some() { "rtl" } else { "ltr" }
             lang=language.map_or("en", RtlLanguage::code)
             class="grid min-w-0 max-w-full justify-items-center gap-3">
            <ButtonGroup class="flex-wrap justify-center" attr:aria-label=t("Message actions", "إجراءات الرسالة", "פעולות בהודעה")>
                <ButtonGroup>
                    <Button variant=Variant::Outline size=Size::Icon attr:aria-label=t("Go back", "رجوع", "חזרה")
                        on:click=move |_| status.set(t("Back to inbox.", "عُدت إلى الرسالة.", "חזרת להודעה."))>
                        <Icon d=ARROW_LEFT attr:class="rtl:rotate-180" />
                    </Button>
                </ButtonGroup>
                <ButtonGroup>
                    <Button variant=Variant::Outline on:click=move |_| status.set(archived)>{archive}</Button>
                    <Button variant=Variant::Outline
                        on:click=move |_| status.set(t("Message reported.", "تم الإبلاغ عن الرسالة في المعاينة.", "ההודעה סומנה לדיווח בתצוגה המקדימה."))>
                        {t("Report", "إبلاغ", "דיווח")}
                    </Button>
                </ButtonGroup>
                <ButtonGroup>
                    <Button variant=Variant::Outline on:click=move |_| status.set(postponed)>{snooze}</Button>
                    <DropdownMenu>
                        <DropdownMenuTrigger size=Size::Icon attr:aria-label=t("More message actions", "المزيد من الخيارات", "אפשרויות נוספות")>
                            <Icon d=ELLIPSIS />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="min-w-44">
                            <DropdownMenuGroup>
                                <DropdownMenuItem on:click=move |_| status.set(t("Message marked as read.", "وُسمت الرسالة كمقروءة.", "ההודעה סומנה כנקראה."))>
                                    <Icon d=MAIL />{t("Mark as read", "تحديد كمقروءة", "סימון כנקראה")}
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| status.set(archived)>
                                    <Icon d=ARCHIVE />{archive}
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem on:click=move |_| status.set(postponed)>
                                    <Icon d=CLOCK />{snooze}
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| status.set(t("Added to calendar.", "أُضيفت إلى التقويم في المعاينة.", "ההודעה נוספה ליומן בתצוגה המקדימה."))>
                                    <Icon d=CALENDAR />{t("Add to calendar", "إضافة إلى التقويم", "הוספה ליומן")}
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| status.set(t("Added to list.", "أُضيفت إلى القائمة.", "ההודעה נוספה לרשימה."))>
                                    <Icon d=LIST_FILTER />{t("Add to list", "إضافة إلى قائمة", "הוספה לרשימה")}
                                </DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger><Icon d=TAG />{t("Label as", "اختيار تصنيف", "בחירת תווית")}</DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuRadioGroup value=label>
                                            <DropdownMenuRadioItem value="personal">{t("Personal", "شخصي", "אישי")}</DropdownMenuRadioItem>
                                            <DropdownMenuRadioItem value="work">{t("Work", "عمل", "עבודה")}</DropdownMenuRadioItem>
                                            <DropdownMenuRadioItem value="other">{t("Other", "أخرى", "אחר")}</DropdownMenuRadioItem>
                                        </DropdownMenuRadioGroup>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem variant=ItemVariant::Destructive
                                on:click=move |_| status.set(t("Moved to trash.", "نُقلت الرسالة إلى المهملات في المعاينة.", "ההודעה הועברה לאשפה בתצוגה המקדימה."))>
                                <Icon d=TRASH />{t("Move to trash", "نقل إلى المهملات", "העברה לאשפה")}
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </ButtonGroup>
            </ButtonGroup>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{status}</p>
        </div>
    }
}
// </hero>

// <input>
fn input() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Input attr:aria-label="Search" attr:placeholder="Search..." />
            <Button variant=Variant::Outline attr:aria-label="Search">
                <Icon d=SEARCH />
            </Button>
        </ButtonGroup>
    }
}
// </input>

// <text>
fn text() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroupText>"https://"</ButtonGroupText>
            <Input attr:aria-label="Website" attr:placeholder="example.com" />
            <Button variant=Variant::Outline>"Save"</Button>
        </ButtonGroup>
    }
}
// </text>

// <labeled_field>
fn labeled_field() -> impl IntoView {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = format!("group-project-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    view! {
        <ButtonGroup>
            <ButtonGroupText for_id=id.clone()>"Project"</ButtonGroupText>
            <Input attr:id=id attr:placeholder="Project name" />
        </ButtonGroup>
    }
}
// </labeled_field>

// <input_group>
fn input_group() -> impl IntoView {
    let (voice, set_voice) = signal(false);
    view! {
        <ButtonGroup class="[--radius:9999rem]">
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Add">
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <InputGroup>
                    <InputGroupInput
                        attr:aria-label="Message"
                        attr:disabled=move || voice.get()
                        attr:placeholder=move || {
                            if voice.get() { "Record and send audio..." } else { "Send a message..." }
                        }
                    />
                    <InputGroupAddon align=AddonAlign::InlineEnd>
                        <Tooltip>
                            <TooltipTrigger
                                variant=Variant::Ghost
                                size=Size::IconXs
                                class="rounded-full! aria-pressed:bg-orange-100 aria-pressed:text-orange-700 dark:aria-pressed:bg-orange-800 dark:aria-pressed:text-orange-100"
                                attr:aria-label="Voice mode"
                                attr:aria-pressed=move || voice.get().to_string()
                                on:click=move |_| set_voice.update(|on| *on = !*on)
                            >
                                <Icon d=AUDIO_LINES />
                            </TooltipTrigger>
                            <TooltipContent>"Voice mode"</TooltipContent>
                        </Tooltip>
                    </InputGroupAddon>
                </InputGroup>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </input_group>

// <dropdown>
fn dropdown() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=Variant::Outline>"Follow"</Button>
            <DropdownMenu>
                <DropdownMenuTrigger size=Size::Icon attr:aria-label="More options"><Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-48">
                <DropdownMenuItem>
                    <Icon d=VOLUME_OFF />
                    "Mute conversation"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Icon d=CHECK />
                    "Mark as read"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Icon d=ALERT />
                    "Report conversation"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Icon d=USER_X />
                    "Block user"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Icon d=SHARE />
                    "Share conversation"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Icon d=COPY />
                    "Copy conversation"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive>
                    <Icon d=TRASH />
                    "Delete conversation"
                </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
// </dropdown>

// <select>
fn select() -> impl IntoView {
    let currency = RwSignal::new("$".to_owned());
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Select label="Currency" class="w-14 font-mono" value=currency
                    on_change=move |symbol| currency.set(symbol)>
                    <button type="button">{currency}</button>
                    <option value="$">"$ "<span class="font-sans text-muted-foreground">"US Dollar"</span></option>
                    <option value="€">"€ "<span class="font-sans text-muted-foreground">"Euro"</span></option>
                    <option value="£">"£ "<span class="font-sans text-muted-foreground">"British Pound"</span></option>
                </Select>
                <Input attr:aria-label="Amount" attr:placeholder="10.00" attr:inputmode="decimal" />
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Send">
                    <Icon d=ARROW_RIGHT />
                </Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </select>

// <popover>
fn popover() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=Variant::Outline>
                <Icon d=BOT attr:data-icon="inline-start" />
                <ButtonLabel>"Assistant"</ButtonLabel>
            </Button>
            <Popover>
                <PopoverTrigger size=Size::Icon attr:aria-label="Open task popover">
                    <Icon d=CHEVRON_DOWN />
                </PopoverTrigger>
                <PopoverContent align=Align::End class="w-72 p-3">
                    <PopoverHeader>
                        <PopoverTitle>"Start a new task"</PopoverTitle>
                        <PopoverDescription>"Describe the task in plain words."</PopoverDescription>
                    </PopoverHeader>
                    <Textarea class="resize-none"
                        attr:aria-label="Task description"
                        attr:placeholder="I need to..."
                    />
                    <p class="text-xs text-muted-foreground">
                        "A pull request will be opened for review."
                    </p>
                </PopoverContent>
            </Popover>
        </ButtonGroup>
    }
}
// </popover>
