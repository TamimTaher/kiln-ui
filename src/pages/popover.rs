use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::field::*;
use crate::ui::input::*;
use crate::ui::popover::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "popover",
    group: "Overlays",
    title: "Popover",
    icon: crate::icons::NAV_POPOVER,
    summary: "A panel that opens beside its button for a quick edit or a short note, and closes on Escape or a click outside.",
    intro: "A popover is a small panel that opens beside the button that pressed it, for a short note, a couple of settings or a quick edit such as a layer's width and height. Focus moves into it when it opens, and Escape or a click outside closes it. When the task needs the whole screen and an explicit Cancel, use a Dialog. For a one-line hint that shows on hover or focus and holds nothing to click, a Tooltip is lighter.",
    file: "src/ui/popover.rs",
    source: include_str!("../ui/popover.rs"),
    depends: &["button", "dialog", "hover-card"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::popover::*;

view! {
    <Popover>
        <PopoverTrigger>"Open popover"</PopoverTrigger>
        <PopoverContent class="w-64 max-w-full">
            <PopoverHeader>
                <PopoverTitle>"Dimensions"</PopoverTitle>
                <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
            </PopoverHeader>
        </PopoverContent>
    </Popover>
}"#,
    a11y: "The trigger is a button with `aria-expanded` and `aria-haspopup=\"dialog\"`, and the panel is a `role=\"dialog\"` named by PopoverTitle and described by PopoverDescription. Focus moves to the first field when the popover opens and back to the trigger on Escape. It isn't trapped, so tabbing past the last field leaves the panel and closes it. Give every popover a PopoverTitle, or an `attr:aria-label` on PopoverContent when it has none.",
    keys: &[
        ("Space", "When focus is on the trigger, opens or closes the popover."),
        ("Enter", "When focus is on the trigger, opens or closes the popover."),
        ("Tab", "Moves focus to the next focusable element in the popover. From the last one, focus moves to the element after the trigger and the popover closes."),
        ("Shift+Tab", "Moves focus to the previous focusable element in the popover, and from the first one back to the trigger."),
        ("Esc", "Closes the popover and moves focus to the trigger."),
    ],
    demos: &[
        ("animated", "Animated", "The panel grows from the trigger with a small overshoot, including when opened by keyboard. Import `overlay_motion.css` when using the variant in your app."),
        ("basic", "Basic", "A title, Dimensions, and one line of description, with no fields under them. The panel lines up with the start of the button instead of its center, so it reads as a note pinned to that control. Pick this shape for a definition, a status or a short explanation that someone reads and then dismisses with Escape or a click elsewhere."),
        ("alignments", "Alignments", "Three small buttons, Start, Center and End, each open a narrow panel lined up with that edge of the button. `align` on PopoverContent sets it to `Start`, `Center` or `End`. Near the edge of the screen, align toward the inside, and keep one alignment across a toolbar so its panels don't jump around."),
        ("form", "Form", "The Dimensions panel as a small form, with Width and Height fields, Cancel and Save. The demo holds the open state, so Save, or Enter in a field, stores the size shown beside the trigger and closes the popover. Cancel is a PopoverClose, which closes it without saving. A longer form, or one that must be finished first, belongs in a Dialog."),
        ("rtl", "RTL", "Arabic buttons in a row with `dir` set to `rtl`. The first four set `side` to `Left`, `Top`, `Bottom` and `Right`. The last two use `InlineStart` and `InlineEnd`, which follow the reading direction, so the start of the line opens on the right."),
    ],
    demo_source: include_str!("popover.rs"),
    render,
    api: &[
        ("Popover", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        (
            "PopoverTrigger",
            &[
                ("variant", "Variant", "Variant::Outline", "Any `Button` variant."),
                ("size", "Size", "Size::Md", "Any `Button` size."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "PopoverContent",
            &[
                ("side", "Side", "Bottom", "`Top`, `Bottom`, `Left`, `Right`, `InlineStart` or `InlineEnd`. It flips to the opposite side when there is no room."),
                ("align", "Align", "Center", "`Start`, `Center` or `End`: which edge of the trigger the panel lines up with."),
                ("class", "String", "\"\"", "Extra classes; a width such as `w-64` replaces `w-72`."),
            ],
        ),
        ("PopoverHeader", &[("class", "String", "\"\"", "Extra classes.")]),
        ("PopoverTitle", &[("class", "String", "\"\"", "Extra classes. Names the panel.")]),
        ("PopoverDescription", &[("class", "String", "\"\"", "Extra classes. Describes the panel.")]),
        (
            "PopoverClose",
            &[
                ("variant", "Variant", "Variant::Outline", "Any `Button` variant."),
                ("size", "Size", "Size::Md", "Any `Button` size."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "PopoverButton",
            &[
                ("label", "String", "required", "Names the trigger and the panel. A trigger and panel in one, which Menu builds on."),
                ("trigger", "ViewFn", "required", "What the trigger button shows."),
                ("align", "Align", "Align::Start", "Which edge of the trigger the panel lines up with."),
                ("variant", "Variant", "Variant::Outline", "Any `Button` variant, for the trigger."),
                ("size", "Size", "Size::Icon", "Any `Button` size, for the trigger."),
                ("role", "&'static str", "\"dialog\"", "The panel's role."),
                ("class", "String", "\"p-3\"", "Classes for the panel. Replaces the default, so include the padding."),
            ],
        ),
    ],
};

demos!(hero, animated, basic, alignments, form, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Open popover"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverHeader>
                    <PopoverTitle>"Dimensions"</PopoverTitle>
                    <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                </PopoverHeader>
                <FieldGroup class="min-w-0 gap-3">
                    <Field class="min-w-0" orientation=FieldOrientation::Horizontal>
                        <FieldLabel class="w-1/2!" html_for="popover-width">"Width"</FieldLabel>
                        <Input class="min-w-0" attr:id="popover-width" attr:value="100%" />
                    </Field>
                    <Field class="min-w-0" orientation=FieldOrientation::Horizontal>
                        <FieldLabel class="w-1/2!" html_for="popover-height">"Height"</FieldLabel>
                        <Input class="min-w-0" attr:id="popover-height" attr:value="25px" />
                    </Field>
                </FieldGroup>
            </PopoverContent>
        </Popover>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Popover animated=true>
            <PopoverTrigger>"Show sharing options"</PopoverTrigger>
            <PopoverContent>
                <PopoverHeader>
                    <PopoverTitle>"Sharing options"</PopoverTitle>
                    <PopoverDescription>"Members of your workspace can see this project."</PopoverDescription>
                </PopoverHeader>
                <PopoverClose>"Done"</PopoverClose>
            </PopoverContent>
        </Popover>
    }
}
// </animated>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger class="w-fit">"Open Popover"</PopoverTrigger>
            <PopoverContent align=Align::Start class="max-w-full">
                <PopoverHeader>
                    <PopoverTitle>"Dimensions"</PopoverTitle>
                    <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                </PopoverHeader>
            </PopoverContent>
        </Popover>
    }
}
// </basic>

// <alignments>
fn alignments() -> impl IntoView {
    let aligns = [(Align::Start, "Start", "start"), (Align::Center, "Center", "center"), (Align::End, "End", "end")];
    view! {
        <div class="flex gap-6">
            {aligns
                .map(|(align, label, edge)| {
                    view! {
                        <Popover>
                            <PopoverTrigger size=Size::Sm>{label}</PopoverTrigger>
                            <PopoverContent
                                align=align
                                class="w-40 max-w-full"
                                attr:aria-label=format!("Aligned to {edge}")
                            >
                                {format!("Aligned to {edge}")}
                            </PopoverContent>
                        </Popover>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </alignments>

// <form>
fn form() -> impl IntoView {
    use leptos::html;
    let open = RwSignal::new(false);
    let size = RwSignal::new(("100%".to_string(), "25px".to_string()));
    let form = NodeRef::<html::Form>::new();
    // Restore the saved values before the trigger opens the native popover.
    let reset_form = move |_| {
        if let Some(form) = form.get_untracked() {
            form.reset();
        }
    };
    // The popover is controlled, so a successful save closes it from here.
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(form) = form.get_untracked() else { return };
        let Ok(data) = web_sys::FormData::new_with_form(&form) else { return };
        let field = |name: &str| data.get(name).as_string().unwrap_or_default();
        size.set((field("width"), field("height")));
        open.set(false);
    };
    view! {
        <div class="flex flex-wrap items-center gap-3">
            <Popover open=open>
                <PopoverTrigger on:click=reset_form>"Edit dimensions"</PopoverTrigger>
                <PopoverContent align=Align::Start class="w-64 max-w-full">
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                    <form node_ref=form class="flex flex-col gap-4" on:submit=submit>
                        <FieldGroup class="min-w-0 gap-3">
                            <Field class="min-w-0" orientation=FieldOrientation::Horizontal>
                                <FieldLabel class="w-1/2!" html_for="popover-form-width">"Width"</FieldLabel>
                                <Input
                                    class="min-w-0"
                                    attr:id="popover-form-width"
                                    attr:name="width"
                                    attr:value=move || size.get().0
                                />
                            </Field>
                            <Field class="min-w-0" orientation=FieldOrientation::Horizontal>
                                <FieldLabel class="w-1/2!" html_for="popover-form-height">"Height"</FieldLabel>
                                <Input
                                    class="min-w-0"
                                    attr:id="popover-form-height"
                                    attr:name="height"
                                    attr:value=move || size.get().1
                                />
                            </Field>
                        </FieldGroup>
                        <div class="flex justify-end gap-2">
                            <PopoverClose size=Size::Sm>"Cancel"</PopoverClose>
                            <Button size=Size::Sm attr:r#type="submit">"Save"</Button>
                        </div>
                    </form>
                </PopoverContent>
            </Popover>
            <p class="text-sm text-muted-foreground">{move || format!("{} by {}", size.get().0, size.get().1)}</p>
        </div>
    }
}
// </form>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let physical = [
        (Side::Left, lang.text("يسار", "שמאל")),
        (Side::Top, lang.text("أعلى", "למעלה")),
        (Side::Bottom, lang.text("أسفل", "למטה")),
        (Side::Right, lang.text("يمين", "ימין")),
    ];
    let logical = [
        (Side::InlineStart, lang.text("بداية السطر", "תחילת השורה")),
        (Side::InlineEnd, lang.text("نهاية السطر", "סוף השורה")),
    ];
    let row = move |sides: &[(Side, &'static str)]| {
        sides
            .iter()
            .map(|&(side, label)| {
                view! {
                    <Popover>
                        <PopoverTrigger>{label}</PopoverTrigger>
                        <PopoverContent side=side class="max-w-full">
                            <PopoverHeader>
                                <PopoverTitle>{lang.text("الأبعاد", "מידות")}</PopoverTitle>
                                <PopoverDescription>{lang.text("اضبط عرض الطبقة وارتفاعها.", "הגדירו את רוחב השכבה ואת גובהה.")}</PopoverDescription>
                            </PopoverHeader>
                        </PopoverContent>
                    </Popover>
                }
            })
            .collect_view()
    };
    view! {
        <div class="grid gap-4" dir="rtl" lang=lang.code()>
            <div class="flex flex-wrap justify-center gap-2">{row(&physical)}</div>
            <div class="flex flex-wrap justify-center gap-2">{row(&logical)}</div>
        </div>
    }
}
// </rtl>
