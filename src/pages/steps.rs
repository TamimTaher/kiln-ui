use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::steps::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "steps",
    group: "Navigation",
    title: "Steps",
    icon: crate::icons::NAV_STEPS,
    summary: "An ordered flow with numbered markers, Back and Next, and the current step's content, for wizards and checkouts.",
    intro: "Steps lay out an ordered flow as a row of numbered markers, with the current step's content under them and Back and Next to move along: a signup, a checkout, an onboarding wizard. Reach for them when each step builds on the one before. For views with no order, use Tabs. To show how far a single task has run, with nothing to visit, a progress bar is enough.",
    file: "src/ui/steps.rs",
    source: include_str!("../ui/steps.rs"),
    depends: &["button", "dialog", "dropdown-menu", "popover", "tabs"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::steps::*;

view! {
    <Steps count=2>
        <StepsList>
            <StepsItem index=0>
                <StepsTrigger><StepsIndicator>"1"</StepsIndicator><StepsTitle>"Info"</StepsTitle></StepsTrigger>
                <StepsSeparator />
            </StepsItem>
            <StepsItem index=1>
                <StepsTrigger><StepsIndicator>"2"</StepsIndicator><StepsTitle>"Team"</StepsTitle></StepsTrigger>
            </StepsItem>
        </StepsList>
        <StepsContent index=0>"Your details"</StepsContent>
        <StepsContent index=1>"Invite your team"</StepsContent>
        <StepsNext>"Next"</StepsNext>
    </Steps>
}"#,
    a11y: "The list is a `tablist` and each trigger a `tab`, with `aria-selected` on the current step's trigger and `aria-current` on its StepsItem. Each step's content is a `tabpanel` labelled by its trigger, and the list is a single tab stop. Two things are left to you. The indicator is hidden from screen readers, so a trigger needs a StepsTitle or an `attr:aria-label` to have a name. And nothing announces a new step, so after Next, move focus to the new step's heading or first field.",
    keys: &[
        ("Tab", "Moves focus onto the list's one stop: the current step's trigger, or the last trigger once every step is done. Step content is not a tab stop."),
        ("ArrowRight", "In a horizontal list, moves focus to the next enabled trigger, wrapping from the last to the first. In a right-to-left list it moves to the previous one."),
        ("ArrowLeft", "In a horizontal list, moves focus to the previous enabled trigger, wrapping from the first to the last. In a right-to-left list it moves to the next one."),
        ("ArrowDown", "In a vertical list, moves focus to the next enabled trigger, wrapping around."),
        ("ArrowUp", "In a vertical list, moves focus to the previous enabled trigger, wrapping around."),
        ("Home", "Moves focus to the first enabled trigger."),
        ("End", "Moves focus to the last enabled trigger."),
        ("Enter", "Opens the focused trigger's step. The arrow keys only move focus."),
        ("Space", "Opens the focused trigger's step."),
    ],
    demos: &[
        ("controlled", "Controlled", "Three steps, Your details, Company details and Invite your team, with Back, Next and Reset buttons of the page's own below them. The index lives in a signal passed as `step`, so a click on a trigger and the buttons change the same value. Control it when something outside the wizard decides the step, such as a saved draft or a URL parameter."),
        ("description", "Description", "Each trigger holds a number, a title and a one-word description under it: Info over Personal, Docs over Company, Team over Create. The row then says what each step covers before anyone opens it. Keep the description to a word or two, because a sentence wraps inside the trigger and squeezes the separators between steps."),
        ("icon", "Icon", "A person, a drive and a credit card stand in for the numbers, for account, storage and payment. The icons are hidden from screen readers just as numbers would be, so each StepsTrigger carries an `attr:aria-label`, Account, Storage or Payment, to give it a name. Pick icons when each step is something people recognize at a glance."),
        ("loading", "Loading", "The first indicator spins in place of its number, and every StepsTrigger is disabled, so no click or arrow key can move off a step while it saves or checks. The spinner is hidden from screen readers with the rest of the indicator, so the first trigger's label says the step is loading. Turn the triggers back on once the check finishes."),
        ("title", "Title", "A number and a one-word name for each step: Info, Docs and Team. StepsTitle in the trigger is the smallest label that tells people what comes next, and it gives the trigger its accessible name, since the number is hidden from screen readers. Use it whenever position alone doesn't explain the sequence."),
        ("vertical", "Vertical", "Info, Docs and Team run down the side with `orientation` set to `Vertical` on Steps, each separator a line from one indicator to the next. The current step's content sits beside the list with Back and Next under it, and a Completed panel replaces it after the last step. Use it beside a preview, and keep the row across the top of a short form."),
    ],
    demo_source: include_str!("steps.rs"),
    render,
    api: &[
        (
            "Steps",
            &[
                ("count", "usize", "required", "How many steps there are."),
                ("step", "Option<RwSignal<usize>>", "None", "The current step, from 0 to `count`, when you keep it."),
                ("orientation", "Orientation", "Horizontal", "`Vertical` runs the list down the side."),
            ],
        ),
        ("StepsItem / StepsContent", &[("index", "usize", "required", "The step's place, from 0.")]),
        ("StepsTrigger", &[("disabled", "bool", "false", "No click or key can open it.")]),
        ("StepsNext / StepsPrevious", &[("variant", "Variant", "Default", "Any `Button` variant."), ("size", "Size", "Size::Md", "Any `Button` size.")]),
        ("StepsList / StepsIndicator / StepsSeparator / StepsTitle / StepsDescription / StepsCompletedContent", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, controlled, description, icon, loading, title, vertical);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Steps class="w-full max-w-md" count=3>
            <StepsList>
                {(0..3)
                    .map(|i| {
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger attr:aria-label=format!("Step {}", i + 1)>
                                    <StepsIndicator>{i + 1}</StepsIndicator>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
            {(0..3)
                .map(|i| {
                    view! {
                        <StepsContent index=i class="flex h-full items-center justify-center rounded-md border border-border">
                            <p class="text-sm text-muted-foreground">{format!("Step {}", i + 1)}</p>
                        </StepsContent>
                    }
                })
                .collect_view()}
            <StepsCompletedContent class="flex h-full items-center justify-center rounded-md border border-border">
                <p class="text-sm text-muted-foreground">"All steps completed. You're all set!"</p>
            </StepsCompletedContent>
            <div class="flex flex-row-reverse gap-2">
                <StepsNext>"Next"<Icon d=CHEVRON_RIGHT /></StepsNext>
                <StepsPrevious variant=Variant::Outline><Icon d=CHEVRON_LEFT />"Back"</StepsPrevious>
            </div>
        </Steps>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let items = [
        ("Your details", "Please provide your name and email address."),
        ("Company details", "A few details about your company."),
        ("Invite your team", "Start collaborating with your team."),
    ];
    let step = RwSignal::new(0);
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4">
            <Steps class="w-full" count=items.len() step=step>
                <StepsList>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, (title, _))| {
                            view! {
                                <StepsItem index=i>
                                    <StepsTrigger>
                                        <StepsIndicator>{i + 1}</StepsIndicator>
                                        <StepsTitle>{title}</StepsTitle>
                                    </StepsTrigger>
                                    <StepsSeparator />
                                </StepsItem>
                            }
                        })
                        .collect_view()}
                </StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (_, content))| view! { <StepsContent index=i><p class="text-muted-foreground">{content}</p></StepsContent> })
                    .collect_view()}
                <StepsCompletedContent><p class="text-muted-foreground">"All steps completed. You're all set!"</p></StepsCompletedContent>
            </Steps>
            <div class="flex gap-2">
                <Button variant=Variant::Outline on:click=move |_| step.update(|s| *s = s.saturating_sub(1))>"Back"</Button>
                <Button on:click=move |_| step.update(|s| *s = (*s + 1).min(items.len()))>"Next"</Button>
                <Button variant=Variant::Ghost on:click=move |_| step.set(0)>"Reset"</Button>
            </div>
        </div>
    }
}
// </controlled>

// <description>
fn description() -> impl IntoView {
    let items = [("Info", "Personal"), ("Docs", "Company"), ("Team", "Create")];
    view! {
        <Steps class="w-full max-w-md" count=items.len()>
            <StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (title, description))| {
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger>
                                    <StepsIndicator>{i + 1}</StepsIndicator>
                                    <div class="flex flex-col items-start gap-1">
                                        <StepsTitle>{title}</StepsTitle>
                                        <StepsDescription>{description}</StepsDescription>
                                    </div>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
        </Steps>
    }
}
// </description>

// <icon>
fn icon() -> impl IntoView {
    let items = [(USER, "Account"), (HARD_DRIVE, "Storage"), (CREDIT_CARD, "Payment")];
    view! {
        <Steps class="w-full max-w-md" count=items.len()>
            <StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (icon, label))| {
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger attr:aria-label=label>
                                    <StepsIndicator><Icon d=icon /></StepsIndicator>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
        </Steps>
    }
}
// </icon>

// <loading>
fn loading() -> impl IntoView {
    let items = [true, false, false];
    view! {
        <Steps class="w-full max-w-md" count=items.len()>
            <StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, busy)| {
                        let label = if busy { format!("Step {}, loading", i + 1) } else { format!("Step {}", i + 1) };
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger disabled=true attr:aria-label=label>
                                    <StepsIndicator>
                                        {if busy {
                                            view! { <span class="flex animate-spin"><Icon d=LOADER_CIRCLE /></span> }.into_any()
                                        } else {
                                            (i + 1).into_any()
                                        }}
                                    </StepsIndicator>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
        </Steps>
    }
}
// </loading>

// <title>
fn title() -> impl IntoView {
    let items = ["Info", "Docs", "Team"];
    view! {
        <Steps class="w-full max-w-md" count=items.len()>
            <StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, title)| {
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger>
                                    <StepsIndicator>{i + 1}</StepsIndicator>
                                    <StepsTitle>{title}</StepsTitle>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
        </Steps>
    }
}
// </title>

// <vertical>
fn vertical() -> impl IntoView {
    let items = [("Info", "Personal"), ("Docs", "Company"), ("Team", "Create")];
    view! {
        <Steps class="h-64 w-full max-w-md" count=items.len() orientation=Orientation::Vertical>
            <StepsList>
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (title, description))| {
                        view! {
                            <StepsItem index=i>
                                <StepsTrigger>
                                    <StepsIndicator>{i + 1}</StepsIndicator>
                                    <span class="flex flex-col items-start gap-1">
                                        <StepsTitle>{title}</StepsTitle>
                                        <StepsDescription>{description}</StepsDescription>
                                    </span>
                                </StepsTrigger>
                                <StepsSeparator />
                            </StepsItem>
                        }
                    })
                    .collect_view()}
            </StepsList>
            <div class="flex flex-1 flex-col gap-4">
                {items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (_, description))| {
                        view! {
                            <StepsContent index=i class="flex h-full items-center justify-center rounded-md border border-border">
                                <p class="text-muted-foreground">{description}</p>
                            </StepsContent>
                        }
                    })
                    .collect_view()}
                <StepsCompletedContent class="flex h-full items-center justify-center rounded-md border border-border">
                    <p class="text-muted-foreground">"Completed"</p>
                </StepsCompletedContent>
                <div class="flex flex-row-reverse gap-2">
                    <StepsNext variant=Variant::Outline>"Next"<Icon d=CHEVRON_RIGHT /></StepsNext>
                    <StepsPrevious variant=Variant::Outline><Icon d=CHEVRON_LEFT />"Back"</StepsPrevious>
                </div>
            </div>
        </Steps>
    }
}
// </vertical>
