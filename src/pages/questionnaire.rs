use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::questionnaire::*;
use crate::ui::select::Select;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "questionnaire",
    group: "Inputs",
    title: "Questionnaire",
    icon: crate::icons::NAV_LIST,
    summary: "Asks one question at a time, with choices, a typed answer, skip and keyboard shortcuts, and submits every answer as one form.",
    intro: "A questionnaire asks one question at a time, with a few choices or a typed answer and buttons to go back, skip or move on, and posts every answer as one form at the end. It suits onboarding, a survey or an intake where each answer is quick. When people should see and correct everything at once, a form of Field groups is faster.",
    file: "src/ui/questionnaire.rs",
    source: include_str!("../ui/questionnaire.rs"),
    depends: &["button", "input"],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/panel_size.rs", include_str!("../ui/panel_size.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::questionnaire::*;

view! {
    <Questionnaire
        class="w-full max-w-sm"
        on_submit=move |answers: Vec<(String, String)>| save(answers)
    >
        <QuestionnaireProgress />
        <QuestionnaireItem name="contact" required=true>
            <QuestionnaireTitle>"How should we reach you?"</QuestionnaireTitle>
            <QuestionnaireChoices>
                <QuestionnaireChoice value="email">"Email"</QuestionnaireChoice>
                <QuestionnaireChoice value="chat">"Chat"</QuestionnaireChoice>
                <QuestionnaireChoice value="phone">"Phone"</QuestionnaireChoice>
            </QuestionnaireChoices>
            <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireItem name="topics" multiple=true>
            <QuestionnaireTitle>"What should our updates cover?"</QuestionnaireTitle>
            <QuestionnaireDescription>"Pick any, or skip."</QuestionnaireDescription>
            <QuestionnaireChoices>
                <QuestionnaireChoice value="billing">"Billing"</QuestionnaireChoice>
                <QuestionnaireChoice value="fixes">"Bug fixes"</QuestionnaireChoice>
                <QuestionnaireChoice value="features">"New features"</QuestionnaireChoice>
            </QuestionnaireChoices>
            <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireActions>
            <QuestionnairePrevious />
            <QuestionnaireSkip />
            <QuestionnaireNext />
            <QuestionnaireSubmit />
        </QuestionnaireActions>
    </Questionnaire>
}"#,
    a11y: "Each question is a fieldset named by its QuestionnaireTitle, which renders a legend, and its description and any error are tied to it through aria-describedby. Questions that aren't current are hidden, and Next or Previous moves focus to the new question. QuestionnaireProgress is a progressbar in a polite live region, and an error is an alert. Left to you: a `label` for each QuestionnaireInput, and your own words for the English defaults.",
    keys: &[
        ("Tab", "Moves into the current question's answers, then on to the buttons. Hidden questions are skipped."),
        ("Space", "On a choice, checks it, or toggles it in a `multiple` question."),
        ("Arrow Down", "Moves to the next answer, and from the last back to the first. In a single-answer question it also selects that choice. A typed answer with text in it keeps the key."),
        ("Arrow Up", "Moves to the previous answer, wrapping the same way."),
        ("Arrow Left", "Back to the previous question, unless focus is on a single-answer choice or in a typed answer."),
        ("Arrow Right", "On to the next question once this one is answered or skipped, with the same exceptions."),
        ("Enter", "On a chosen answer or a typed answer, moves on, or submits on the last question."),
        ("Ctrl + Enter", "From anywhere in the questionnaire, moves on or submits once the question is answered. Cmd + Enter on a Mac."),
        ("A-Z / 1-9", "With `shortcuts` on, picks the choice marked with that key, outside a typed answer."),
    ],
    demos: &[
        ("multiple", "Multiple", "`multiple` on QuestionnaireItem turns the choices into checkboxes, here the sources an agent should inspect: source files, tests and docs. Every checked value submits under the item's name, so `on_submit` gets one pair per checked box. Use it when several answers are honest and you can act on any combination of them."),
        ("freeform", "Freeform", "A QuestionnaireInput after the three choices lets people type an approach the options missed. Typing clears the chosen option and the text submits under the item's name in its place, while picking an option again leaves the text on screen but out of the submission. The input has no visible label, so it takes `label` for screen readers."),
        ("skip", "Skip", "The middle question, about constraints, is optional, so QuestionnaireSkip shows on it and stays hidden on the two required ones around it. Skipping clears any choice there, sends nothing for it, and fires `on_status_change` with `Skipped`, which the line after Save uses to tell a skip from an answer. Offer it on a question that helps but shouldn't block anyone."),
        ("shortcuts", "Shortcuts", "`shortcuts` gives each choice a key at the end of its row, letters from A or numbers from 1, and the select above switches between the two or turns them off. A key picks its choice while focus is anywhere in the questionnaire outside a typed answer. Use letters for a tool people drive from the keyboard, and leave them off on a survey that's mostly tapped."),
        ("validation", "Validation", "Both questions are required, and on submit a plain Rust check looks at them together: a public audience with only a summary fails. The handler stores the message, marks the detail question `invalid`, sends people back to it through the controlled `item`, and shows the message in QuestionnaireError. Use this for rules across answers, since a missing answer is caught before `on_submit` ever runs."),
        ("controlled", "Controlled", "`item` and `on_item_change` keep the current question's name in a signal, and the line above the form turns it into a checkpoint label. Take control when something outside the questionnaire has to know where people are, or has to send them to a question. Setting `item` from your own code also moves focus to that question."),
        ("resume", "Resume", "The flow reopens on its second question, with a saved migration type, two checked verification steps and a note filled in through `default_checked` and `default_value`. The Reset button resets the form, which puts every answer back to those defaults and returns to `default_item`, and `on_reset` says so. Use it when people come back to a draft they left halfway."),
        ("conditional", "Conditional", "The environment question is `disabled` until Cloud is picked, so a local run goes straight from runtime to approval. A disabled question leaves the progress count and the submission, and the runtime choice is held in a signal so the count updates as people click. Use it for a follow-up that only applies to one answer."),
        ("navigation_state", "Navigation state", "`disable_until_answered` disables Next and Submit while the current question has no answer, and both buttons carry `data-status`, which reads unanswered, answered or skipped, for styling. Use this when a blocked button should look blocked. Without it, Next stays enabled and shows the error when pressed."),
        ("progress", "Progress", "QuestionnaireProgress takes children in place of its line of text, and `use_questionnaire` gives them the current number and the total. Here they draw one bar segment per question with the count under it, while the wrapper keeps the progressbar role and its live announcement. Use it when the default line of text is too quiet for a longer flow."),
        ("animated_items", "Animated questions", "Each question slides out before the next slides in. The panel adjusts to the new question’s height."),
        ("dialog", "Questionnaire in a dialog", "Submit a preference or dismiss the dialog without saving."),
        ("card", "Card", "The questions sit in a card: progress in the header, each title styled as the card's title, and the buttons in a footer above a border. Use the card when the questionnaire is the main thing on the page."),
    ],
    demo_source: include_str!("questionnaire.rs"),
    render,
    api: &[
        (
            "Questionnaire",
            &[
                ("item", "Option<Signal<String>>", "None", "The current question's name, when you hold it."),
                ("default_item", "Option<String>", "None", "The question to open on; the first when left out."),
                ("on_item_change", "Option<Callback<String>>", "None", "Runs with the new question's name."),
                ("shortcuts", "MaybeProp<Shortcuts>", "Off", "`Off`, `Letters` or `Numbers`."),
                ("disable_until_answered", "bool", "false", "Disable Next and Submit while the question is unanswered."),
                ("on_submit", "Option<Callback<Vec<(String, String)>>>", "None", "Runs with every name and value; without it, the form submits normally."),
                ("on_reset", "Option<Callback<()>>", "None", "Runs after a reset puts the answers back."),
                ("animated", "bool", "false", "Slides each question out before bringing in the next from its direction."),
                ("class", "String", "\"\"", "Extra classes for the form."),
            ],
        ),
        (
            "QuestionnaireItem",
            &[
                ("name", "String", "", "Its answers submit under this name."),
                ("required", "bool", "false", "Takes the Skip button away."),
                ("multiple", "bool", "false", "Checkboxes instead of radio buttons."),
                ("disabled", "MaybeProp<bool>", "false", "Leaves it out of the flow, the count and the submission."),
                ("invalid", "MaybeProp<bool>", "false", "Marks the answer wrong and shows the error message."),
                ("on_status_change", "Option<Callback<ItemStatus>>", "None", "Runs with `Unanswered`, `Answered` or `Skipped`."),
                ("class", "String", "\"\"", "Extra classes for the fieldset."),
            ],
        ),
        (
            "QuestionnaireChoice",
            &[
                ("value", "String", "", "What submits when it's checked."),
                ("default_checked", "bool", "false", "Checked at the start and after a reset."),
                ("disabled", "bool", "false", "Can't be picked."),
                ("class", "String", "\"\"", "Extra classes for the row."),
            ],
        ),
        (
            "QuestionnaireInput",
            &[
                ("label", "String", "", "Names the field for screen readers."),
                ("placeholder", "Option<String>", "None", "Hint text."),
                ("default_value", "Option<String>", "None", "The text at the start and after a reset."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("QuestionnaireError", &[("message", "MaybeProp<String>", "None", "Shown while the item is `invalid`.")]),
        ("QuestionnaireProgress", &[("children", "Option<Children>", "None", "Your own drawing in place of the text.")]),
        (
            "QuestionnaireTitle / Description / Choices / Actions",
            &[("class", "String", "\"\"", "Extra classes.")],
        ),
        (
            "QuestionnairePrevious / Skip / Next / Submit",
            &[("children", "Option<Children>", "None", "A label in place of the English default.")],
        ),
    ],
};

demos!(
    hero, multiple, freeform, skip, shortcuts, validation, controlled, resume, conditional,
    navigation_state, progress, animated_items, card, dialog,
);

// <animated_items>
fn animated_items() -> impl IntoView {
    let submitted = RwSignal::new(false);
    let submit = move |_: Vec<(String, String)>| submitted.set(true);
    view! {
        <div class="w-full max-w-sm">
            <Questionnaire animated=true on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnairePanels>
                    <QuestionnaireItem name="format" required=true>
                        <QuestionnaireTitle>"Which workshop format works for you?"</QuestionnaireTitle>
                        <QuestionnaireChoices><QuestionnaireChoice value="online">"Online"</QuestionnaireChoice><QuestionnaireChoice value="onsite">"Onsite"</QuestionnaireChoice></QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                    <QuestionnaireItem name="time" required=true>
                        <QuestionnaireTitle>"When should it start?"</QuestionnaireTitle>
                        <QuestionnaireChoices><QuestionnaireChoice value="morning">"Morning"</QuestionnaireChoice><QuestionnaireChoice value="afternoon">"Afternoon"</QuestionnaireChoice><QuestionnaireChoice value="evening">"Evening"</QuestionnaireChoice></QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                </QuestionnairePanels>
                <QuestionnaireActions><QuestionnairePrevious /><QuestionnaireNext /><QuestionnaireSubmit /></QuestionnaireActions>
            </Questionnaire>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">
                {move || submitted.get().then_some("Workshop preferences saved.")}
            </p>
        </div>
    }
}
// </animated_items>

// <dialog>
fn dialog() -> impl IntoView {
    let open = RwSignal::new(false);
    let saved = RwSignal::new(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        if let Some((_, site)) = answers.first() {
            saved.set(format!("Saved location: {site}"));
        }
        open.set(false);
    };
    view! {
        <div class="grid gap-3">
            <Dialog open=open>
                <DialogTrigger>"Choose a field trip"</DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Field trip preferences"</DialogTitle>
                        <DialogDescription>"Choose the location for this month’s tour."</DialogDescription>
                    </DialogHeader>
                    <Show when=move || open.get()>
                    <Questionnaire on_submit=submit>
                            <QuestionnaireItem name="site" required=true>
                                <QuestionnaireTitle>"Where would you like to go?"</QuestionnaireTitle>
                                <QuestionnaireChoices>
                                    <QuestionnaireChoice value="Museum">"Museum"</QuestionnaireChoice>
                                    <QuestionnaireChoice value="Botanical garden">"Botanical garden"</QuestionnaireChoice>
                                </QuestionnaireChoices>
                                <QuestionnaireError />
                            </QuestionnaireItem>
                            <QuestionnaireActions><QuestionnaireSubmit /></QuestionnaireActions>
                        </Questionnaire>
                    </Show>
                </DialogContent>
            </Dialog>
            <p role="status" class="text-sm text-muted-foreground">{saved}</p>
        </div>
    }
}
// </dialog>

// <hero>
fn hero() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let list: Vec<String> = answers.iter().map(|(name, value)| format!("{name}: {value}")).collect();
        set_sent.set(list.join(", "));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire shortcuts=Shortcuts::Letters on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnaireItem name="direction" required=true>
                    <QuestionnaireTitle>"What should the agent build?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Choose one, or write your own."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="timeline">"Timeline"</QuestionnaireChoice>
                        <QuestionnaireChoice value="approvals">"Approvals"</QuestionnaireChoice>
                        <QuestionnaireChoice value="handoffs">"Handoffs"</QuestionnaireChoice>
                        <QuestionnaireInput label="Another feature" placeholder="Something else…" />
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="updates" multiple=true>
                    <QuestionnaireTitle>"What should updates include?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Select all that apply, or skip."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="progress">"Progress"</QuestionnaireChoice>
                        <QuestionnaireChoice value="decisions">"Decisions"</QuestionnaireChoice>
                        <QuestionnaireChoice value="risks">"Risks"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="cadence" required=true>
                    <QuestionnaireTitle>"How often should it report?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="daily">"Daily"</QuestionnaireChoice>
                        <QuestionnaireChoice value="weekly">"Weekly"</QuestionnaireChoice>
                        <QuestionnaireChoice value="change">"On every change"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireSkip />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </hero>

// <multiple>
fn multiple() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let sources: Vec<String> = answers.into_iter().map(|(_, value)| value).collect();
        set_sent.set(format!("Inspecting: {}", sources.join(", ")));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire on_submit=submit>
                <QuestionnaireItem name="sources" multiple=true required=true>
                    <QuestionnaireTitle>"What should the agent inspect?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Select all that apply."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="source">"Source files"</QuestionnaireChoice>
                        <QuestionnaireChoice value="tests">"Tests"</QuestionnaireChoice>
                        <QuestionnaireChoice value="docs">"Docs"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnaireSubmit>"Start"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </multiple>

// <freeform>
fn freeform() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let approach = answers.into_iter().map(|(_, value)| value).next().unwrap_or_default();
        set_sent.set(format!("Approach: {approach}"));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire on_submit=submit>
                <QuestionnaireItem name="approach" required=true>
                    <QuestionnaireTitle>"How should we fix it?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Pick one, or describe your own."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="patch">"Patch the bug"</QuestionnaireChoice>
                        <QuestionnaireChoice value="refactor">"Refactor the module"</QuestionnaireChoice>
                        <QuestionnaireChoice value="rewrite">"Rewrite it"</QuestionnaireChoice>
                        <QuestionnaireInput label="Another approach" placeholder="Something else…" />
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnaireSubmit>"Continue"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </freeform>

// <skip>
fn skip() -> impl IntoView {
    let (constraints, set_constraints) = signal(ItemStatus::Unanswered);
    let (sent, set_sent) = signal(String::new());
    let submit = move |_answers: Vec<(String, String)>| {
        set_sent.set(if constraints.get_untracked() == ItemStatus::Skipped {
            "Saved. Constraints skipped.".to_string()
        } else {
            "Saved with constraints.".to_string()
        });
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnaireItem name="goal" required=true>
                    <QuestionnaireTitle>"What's the goal?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="speed">"Faster builds"</QuestionnaireChoice>
                        <QuestionnaireChoice value="size">"Smaller bundles"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="constraints" multiple=true on_status_change=move |status: ItemStatus| set_constraints.set(status)>
                    <QuestionnaireTitle>"Any constraints?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Optional. Skip if none apply."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="no-deps">"No new dependencies"</QuestionnaireChoice>
                        <QuestionnaireChoice value="no-api">"Keep the public API"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="deadline" required=true>
                    <QuestionnaireTitle>"When is it due?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="week">"This week"</QuestionnaireChoice>
                        <QuestionnaireChoice value="month">"This month"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireSkip />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit>"Save"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </skip>

// <shortcuts>
fn shortcuts() -> impl IntoView {
    let (mode, set_mode) = signal(Shortcuts::Letters);
    let pick = move |value: String| {
        set_mode.set(match value.as_str() {
            "numbers" => Shortcuts::Numbers,
            "off" => Shortcuts::Off,
            _ => Shortcuts::Letters,
        })
    };
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let priority = answers.into_iter().map(|(_, value)| value).next().unwrap_or_default();
        set_sent.set(format!("Priority: {priority}"));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Select label="Shortcut keys" on_change=pick class="w-fit">
                <option value="letters">"Letters"</option>
                <option value="numbers">"Numbers"</option>
                <option value="off">"Off"</option>
            </Select>
            <Questionnaire shortcuts=mode on_submit=submit>
                <QuestionnaireItem name="priority" required=true>
                    <QuestionnaireTitle>"How urgent is it?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="low">"Low"</QuestionnaireChoice>
                        <QuestionnaireChoice value="normal">"Normal"</QuestionnaireChoice>
                        <QuestionnaireChoice value="high">"High"</QuestionnaireChoice>
                        <QuestionnaireChoice value="urgent">"Urgent"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnaireSubmit>"Save"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </shortcuts>

// <validation>
fn validation() -> impl IntoView {
    let (item, set_item) = signal("audience".to_string());
    let (error, set_error) = signal(None::<String>);
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let has = |name: &str, value: &str| answers.iter().any(|(n, v)| n == name && v == value);
        if has("audience", "public") && has("detail", "summary") {
            set_error.set(Some("A public release needs the full report.".to_string()));
            set_item.set("detail".to_string());
        } else {
            set_sent.set("Published.".to_string());
        }
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire item=item on_item_change=move |name: String| set_item.set(name) on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnaireItem name="audience" required=true>
                    <QuestionnaireTitle>"Who will read it?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="internal">"The team"</QuestionnaireChoice>
                        <QuestionnaireChoice value="public">"Everyone"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem
                    name="detail"
                    required=true
                    invalid=Signal::derive(move || error.get().is_some())
                    on:change=move |_| set_error.set(None)
                >
                    <QuestionnaireTitle>"How much detail?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="summary">"A summary"</QuestionnaireChoice>
                        <QuestionnaireChoice value="full">"The full report"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError message=error />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit>"Publish"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </validation>

// <controlled>
fn controlled() -> impl IntoView {
    let (item, set_item) = signal("scope".to_string());
    let checkpoint = move || match item.get().as_str() {
        "scope" => "Checkpoint 1: scope",
        "tests" => "Checkpoint 2: tests",
        _ => "Checkpoint 3: release",
    };
    let (sent, set_sent) = signal(String::new());
    let submit = move |_: Vec<(String, String)>| set_sent.set("Plan saved.".to_string());
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <p class="text-sm font-medium">{checkpoint}</p>
            <Questionnaire item=item on_item_change=move |name: String| set_item.set(name) on_submit=submit>
                <QuestionnaireItem name="scope" required=true>
                    <QuestionnaireTitle>"What's in scope?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="bugfix">"A bug fix"</QuestionnaireChoice>
                        <QuestionnaireChoice value="feature">"A feature"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="tests" required=true>
                    <QuestionnaireTitle>"Which tests run?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="unit">"Unit"</QuestionnaireChoice>
                        <QuestionnaireChoice value="all">"Everything"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="release" required=true>
                    <QuestionnaireTitle>"How should it ship?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="now">"Right away"</QuestionnaireChoice>
                        <QuestionnaireChoice value="train">"With the next release"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
            </Questionnaire>
            <Button variant=Variant::Ghost size=Size::Sm class="w-fit" on:click=move |_| set_item.set("scope".to_string())>
                "Back to scope"
            </Button>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </controlled>

// <resume>
fn resume() -> impl IntoView {
    let (note, set_note) = signal(String::new());
    let planned = move |_: Vec<(String, String)>| set_note.set("Migration planned.".to_string());
    let reset =move |ev: leptos::ev::MouseEvent| {
        let form = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|button| button.closest("form").ok().flatten())
            .and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok());
        if let Some(form) = form {
            form.reset();
        }
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire
                default_item="verify"
                on_reset=move |_: ()| set_note.set("Back to the saved draft.".to_string())
                on_submit=planned
            >
                <QuestionnaireProgress />
                <QuestionnaireItem name="kind" required=true>
                    <QuestionnaireTitle>"What kind of migration?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="schema" default_checked=true>"Schema"</QuestionnaireChoice>
                        <QuestionnaireChoice value="data">"Data"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="verify" multiple=true required=true>
                    <QuestionnaireTitle>"How should we verify it?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="tests" default_checked=true>"Run the tests"</QuestionnaireChoice>
                        <QuestionnaireChoice value="counts" default_checked=true>"Compare row counts"</QuestionnaireChoice>
                        <QuestionnaireChoice value="snapshot">"Diff a snapshot"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="note">
                    <QuestionnaireTitle>"Anything else?"</QuestionnaireTitle>
                    <QuestionnaireInput label="Note" default_value="Run it after 6 pm." />
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireSkip />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
                <Button variant=Variant::Ghost size=Size::Sm class="w-fit" on:click=reset>
                    "Reset"
                </Button>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{note}</p>
        </div>
    }
}
// </resume>

// <conditional>
fn conditional() -> impl IntoView {
    let (runtime, set_runtime) = signal(String::new());
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let list: Vec<String> = answers.iter().map(|(name, value)| format!("{name}: {value}")).collect();
        set_sent.set(list.join(", "));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnaireItem name="runtime" required=true on:change=move |ev| set_runtime.set(event_target_value(&ev))>
                    <QuestionnaireTitle>"Where does it run?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="local">"Local"</QuestionnaireChoice>
                        <QuestionnaireChoice value="cloud">"Cloud"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem
                    name="environment"
                    required=true
                    disabled=Signal::derive(move || runtime.get() != "cloud")
                >
                    <QuestionnaireTitle>"Which environment?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="staging">"Staging"</QuestionnaireChoice>
                        <QuestionnaireChoice value="production">"Production"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="approval" required=true>
                    <QuestionnaireTitle>"Should it ask before running?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="ask">"Ask me first"</QuestionnaireChoice>
                        <QuestionnaireChoice value="go">"Go ahead"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </conditional>

// <navigation_state>
fn navigation_state() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |_: Vec<(String, String)>| set_sent.set("Plan chosen.".to_string());
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire disable_until_answered=true on_submit=submit>
                <QuestionnaireProgress />
                <QuestionnaireItem name="plan" required=true>
                    <QuestionnaireTitle>"Which plan?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="free">"Free"</QuestionnaireChoice>
                        <QuestionnaireChoice value="pro">"Pro"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                </QuestionnaireItem>
                <QuestionnaireItem name="seats" required=true>
                    <QuestionnaireTitle>"How many seats?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="1">"Just me"</QuestionnaireChoice>
                        <QuestionnaireChoice value="10">"Up to 10"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </navigation_state>

// <progress>
#[component]
fn Segments() -> impl IntoView {
    let state = use_questionnaire();
    view! {
        <div class="flex gap-1">
            {move || {
                let current = state.current.get();
                (1..=state.total.get())
                    .map(|step| {
                        let done = step <= current;
                        view! {
                            <span class=if done {
                                "h-1 flex-1 rounded-full bg-primary"
                            } else {
                                "h-1 flex-1 rounded-full bg-muted"
                            }></span>
                        }
                    })
                    .collect_view()
            }}
        </div>
        <span class="text-xs text-muted-foreground tabular-nums">
            {move || format!("{} of {}", state.current.get(), state.total.get())}
        </span>
    }
}

fn progress() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |_: Vec<(String, String)>| set_sent.set("Welcome aboard.".to_string());
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire on_submit=submit>
                <QuestionnaireProgress class="grid gap-1.5">
                    <Segments />
                </QuestionnaireProgress>
                <QuestionnaireItem name="role" required=true>
                    <QuestionnaireTitle>"What's your role?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="design">"Design"</QuestionnaireChoice>
                        <QuestionnaireChoice value="engineering">"Engineering"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="team" required=true>
                    <QuestionnaireTitle>"How big is your team?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="small">"1 to 10"</QuestionnaireChoice>
                        <QuestionnaireChoice value="large">"More than 10"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="goal" required=true>
                    <QuestionnaireTitle>"What brings you here?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="build">"Building a product"</QuestionnaireChoice>
                        <QuestionnaireChoice value="learn">"Learning"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit />
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </progress>

// <card>
fn card() -> impl IntoView {
    let (sent, set_sent) = signal(String::new());
    let submit = move |answers: Vec<(String, String)>| {
        let picks: Vec<String> = answers.into_iter().map(|(_, value)| value).collect();
        set_sent.set(format!("Creating a {} project.", picks.join(" + ")));
    };
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <Questionnaire class="gap-6 rounded-xl border border-border bg-card p-6 shadow-xs" on_submit=submit>
                <div class="flex items-center justify-between">
                    <span class="text-sm font-medium">"Project setup"</span>
                    <QuestionnaireProgress />
                </div>
                <QuestionnaireItem name="framework" required=true>
                    <QuestionnaireTitle class="text-lg font-semibold">"Pick a framework"</QuestionnaireTitle>
                    <QuestionnaireDescription>"You can change it later."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="leptos">"Leptos"</QuestionnaireChoice>
                        <QuestionnaireChoice value="dioxus">"Dioxus"</QuestionnaireChoice>
                        <QuestionnaireChoice value="yew">"Yew"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="styling" required=true>
                    <QuestionnaireTitle class="text-lg font-semibold">"How will you style it?"</QuestionnaireTitle>
                    <QuestionnaireDescription>"Kiln UI ships with Tailwind classes."</QuestionnaireDescription>
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="tailwind">"Tailwind"</QuestionnaireChoice>
                        <QuestionnaireChoice value="css">"Plain CSS"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions class="border-t border-border pt-4">
                    <QuestionnairePrevious />
                    <QuestionnaireNext />
                    <QuestionnaireSubmit>"Create project"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
            <p class="text-sm text-muted-foreground empty:hidden">{sent}</p>
        </div>
    }
}
// </card>
