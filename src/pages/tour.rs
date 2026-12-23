use crate::icons::PLUS;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::field::*;
use crate::ui::icon::Icon;
use crate::ui::input::Input;
use crate::ui::tour::*;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;
use TourAction::{Dismiss, Next, Prev};

const KEYBOARD: &str = "M10 8h.01M12 12h.01M14 8h.01M16 12h.01M18 8h.01M6 8h.01M7 16h10M8 12h.01M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z";

pub const DOC: Doc = Doc {
    slug: "tour",
    group: "Overlays",
    title: "Tour",
    icon: crate::icons::NAV_TOUR,
    summary: "A product tour: steps that dim the page, outline one element at a time and can wait for a click, typing or data.",
    intro: "A tour walks people through a page one step at a time, on a first visit, a redesigned screen or a new feature. A typical step dims the page, outlines one element and explains it in a small panel with Back and Next. For a single hint on one control, use a Tooltip or a Popover. An announcement with nothing to point at belongs in a Dialog.",
    file: "src/ui/tour.rs",
    source: include_str!("../ui/tour.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::tour::*;

let steps = vec![
    TourStep::dialog("welcome", "Welcome", "A quick look around.")
        .actions(&[(TourAction::Next, "Start tour")]),
    TourStep::tooltip("install", "#install", "Install", "Add it from here.")
        .actions(&[(TourAction::Prev, "Back"), (TourAction::Dismiss, "Done")]),
];

view! {
    <Tour steps=steps>
        <TourTrigger>"Start tour"</TourTrigger>
        <TourContent>
            <TourHeader>
                <TourProgressText />
                <TourTitle />
                <TourDescription />
            </TourHeader>
            <TourFooter>
                <TourPreviousStep />
                <TourNextStep />
            </TourFooter>
        </TourContent>
    </Tour>
}"##,
    a11y: "Each step is an `alertdialog` named by its title and described by its description, and it's a polite live region, so a screen reader reads a new step as it appears. Focus moves into the step's panel, and the outlined element stays usable through the hole in the dim. The buttons that TourActions, TourPreviousStep and TourNextStep draw are named by the labels they show, and the close button in the corner is announced as \"close tour\". When the tour ends, focus isn't moved back to the button that started it.",
    keys: &[
        ("Arrow Right", "Moves to the next step in the tour."),
        ("Arrow Left", "Moves to the previous step in the tour."),
        ("Esc", "Closes the tour."),
        ("Tab / Shift + Tab", "Moves focus between the step's buttons and the rest of the page."),
        ("Enter / Space", "Presses the focused button, such as Next, Back or Close."),
    ],
    demos: &[
        ("async_data", "Async", "The second step fetches a GitHub profile in its effect. The intro dialog stays up while the request runs, then `update` writes the name, public repo count and follower count into the step and `show` opens it on the profile card. A failed request shows an error the same way, while closing the tour mid-request leaves the tour closed."),
        ("custom_spacing", "Custom spacing", "Two dialog steps in a TourContent whose `--space` variable is set to `--spacing(2)`, half its default of `--spacing(4)`. The variable is the panel's padding, and the footer's inset follows it, so the whole panel tightens. Set it at one size, or per breakpoint for a roomier panel on wide screens."),
        ("events", "Events", "Three boxes, a Start Tour button and an event log under them. `on_step_change` adds a line with the step's id each time the tour moves, and `on_status_change` adds one when it starts and when it ends. Use these callbacks to remember who finished the tour or to count where people leave it."),
        ("keyboard_navigation", "Keyboard navigation", "A line under the button names the keys: the right arrow moves on, the left arrow goes back and Escape closes. Both are on in every tour unless you set `keyboard_navigation` or `close_on_escape` to false on Tour. The arrows respond while focus is in the step panel."),
        ("progress", "Progress", "Four tooltip steps with a thin bar along the bottom of the panel, filled to `use_tour_progress()`: 25, 50, 75, then 100 percent. TourProgressText still prints 1 of 4 above the title. The bar is the demo's own element, so copy it when a count alone feels too abstract for a longer tour."),
        ("skip", "Skip", "The first two steps offer Skip beside Next, and Skip is a `Dismiss` action, so it closes the tour from wherever someone is. The last step says Finish and dismisses the same way, with Back beside it. Offer a skip when the walkthrough is optional, so nobody has to sit through it to reach the page."),
        ("step_types", "Step types", "Two dialog steps, centered with no target, open and close the tour. Between them, a tooltip step points at the Target Element box, and a floating step set to `BottomEnd` sits in that corner of the window without dimming the page or pointing at anything. Pick the type by what the step is about: the whole product, one control, or a passing note."),
        ("wait_for_click", "Wait for click", "Add Item, Edit and Delete each get a step with no Next button. Its effect shows the step, waits with `wait_for_event` for a click on the outlined button, then calls `next`. Use this when the lesson is the click itself; keyboard users can Tab to the button and press Enter."),
        ("wait_for_element", "Wait for element", "Clicking Add Item appends a row, and the next step waits for it: its effect calls `wait_for_element` for an element with `data-item` set to `new` and shows the step once the row exists. The previous step stays on screen in the meantime, and if no row appears within five seconds the step dismisses the tour. Use this when the next target is created by the step before it."),
        ("wait_for_input", "Wait for input", "A short form where the name step moves on once the field holds two characters, and the email step once the value looks like an address. Each listens with `wait_for_event` for input and checks a predicate, and the terms step outlines the checkbox row until the box is checked. Use it when going on with an empty or invalid value would skip the lesson."),
    ],
    demo_source: include_str!("tour.rs"),
    render,
    api: &[
        (
            "Tour",
            &[
                ("steps", "Vec<TourStep>", "", "The steps, in order."),
                ("on_step_change", "Option<Callback<&str>>", "None", "Gets each step's id as the tour reaches it."),
                ("on_status_change", "Option<Callback<TourStatus>>", "None", "Hears `Started`, `Completed` and `Dismissed`."),
                ("keyboard_navigation", "bool", "true", "The arrow keys move between steps."),
                ("close_on_escape", "bool", "true", "Escape ends the tour."),
            ],
        ),
        (
            "TourStep",
            &[
                ("dialog / tooltip / floating", "fn", "", "A centered step, one beside the element a selector picks, or one in a corner."),
                ("placement", "Placement", "Bottom", "Where a tooltip step sits; a floating step's corner, `BottomEnd` by default."),
                ("actions", "&[(TourAction, &str)]", "[]", "The buttons: `Prev`, `Next` or `Dismiss`, with their labels."),
                ("effect", "Fn(StepApi) -> Cleanup", "None", "Runs as the step starts; the step shows once it calls `show`."),
            ],
        ),
        ("StepApi", &[("show / next / prev / dismiss / update / target", "fn", "", "What a step's effect can do with the tour.")]),
        ("TourContent", &[("show_close_button", "bool", "true", "The X in the corner."), ("class", "String", "\"\"", "Extra classes; `[--space:--spacing(2)]` sets the padding.")]),
        ("TourTrigger", &[("variant", "Variant", "Outline", "The button's look."), ("size", "Size", "Md", "The button's size.")]),
        ("TourHeader / TourProgressText / TourTitle / TourDescription / TourFooter / TourActions", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(
    hero,
    async_data,
    custom_spacing,
    events,
    keyboard_navigation,
    progress,
    skip,
    step_types,
    wait_for_click,
    wait_for_element,
    wait_for_input
);

// <hero>
fn hero() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("welcome", "Welcome", "This walkthrough stays inside the page. Next steps highlight pieces of this mini app.")
            .actions(&[(Next, "Start tour")]),
        TourStep::tooltip("install", "#tour-install", "Install", "Use the CLI or a manual install from this control.")
            .actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("usage", "#tour-usage", "Usage", "Usage notes live next to install so you can copy a snippet.")
            .placement(Placement::Top)
            .actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::dialog("done", "That’s it", "The overlay, outline and panel follow the page as it scrolls.").actions(&[(Dismiss, "Done")]),
    ];
    view! {
        <Tour steps=steps>
            <div class="flex w-full max-w-lg flex-col overflow-hidden rounded-[14px] border border-border bg-background shadow-sm">
                <header class="flex items-center justify-between gap-3 border-b border-border px-3 py-2.5">
                    <span class="text-sm font-semibold">"Acme UI"</span>
                    <div class="flex items-center gap-1">
                        <Button variant=Variant::Ghost size=Size::Sm attr:id="tour-install">"Install"</Button>
                        <TourTrigger variant=Variant::Default size=Size::Sm>"Start tour"</TourTrigger>
                    </div>
                </header>
                <div class="grid gap-3 p-4 sm:grid-cols-2">
                    <div class="rounded-[10px] border border-border bg-muted/40 p-3">
                        <p class="text-sm font-medium">"Install"</p>
                        <p class="mt-1 text-xs text-muted-foreground">"Add the component with the CLI, then import it."</p>
                    </div>
                    <div id="tour-usage" class="rounded-[10px] border border-border bg-muted/40 p-3">
                        <p class="text-sm font-medium">"Usage"</p>
                        <p class="mt-1 text-xs text-muted-foreground">"Compose steps, then start the tour from a trigger."</p>
                    </div>
                </div>
            </div>
            <TourContent>
                <TourHeader>
                    <TourProgressText />
                    <TourTitle />
                    <TourDescription />
                </TourHeader>
                <TourFooter>
                    <TourPreviousStep />
                    <TourNextStep />
                </TourFooter>
            </TourContent>
        </Tour>
    }
}
// </hero>

// <async_data>
async fn github_user(name: &str) -> Option<(String, f64, f64)> {
    use leptos::wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys;
    let get = |v: &JsValue, key: &str| js_sys::Reflect::get(v, &key.into()).ok();
    let response = JsFuture::from(window().fetch_with_str(&format!("https://api.github.com/users/{name}"))).await.ok()?;
    if get(&response, "ok")?.as_bool() != Some(true) {
        return None;
    }
    let json = get(&response, "json")?.dyn_into::<js_sys::Function>().ok()?.call0(&response).ok()?;
    let data = JsFuture::from(js_sys::Promise::from(json)).await.ok()?;
    let name = get(&data, "name").and_then(|v| v.as_string()).or_else(|| get(&data, "login")?.as_string())?;
    Some((name, get(&data, "public_repos")?.as_f64()?, get(&data, "followers")?.as_f64()?))
}

fn async_data() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("intro", "Async Data Loading", "This tour demonstrates loading data before showing a step.").actions(&[(Next, "Next")]),
        TourStep::tooltip("user-info", "#user-card", "Loading...", "Fetching user data...")
            .actions(&[(Prev, "Back"), (Next, "Next")])
            .effect(|step| {
                // Leaving the step drops the answer, or `show` would reopen the tour.
                let left = std::rc::Rc::new(std::cell::Cell::new(false));
                let gone = left.clone();
                leptos::task::spawn_local(async move {
                    let user = github_user("segunadebayo").await;
                    if gone.get() {
                        return;
                    }
                    match user {
                        Some((name, repos, followers)) => step.update(
                            &format!("Welcome, {name}!"),
                            &format!("You have {repos} public repositories and {followers} followers."),
                        ),
                        None => step.update("User Profile", "Could not load user data. Please try again."),
                    }
                    step.show();
                });
                Some(Box::new(move || left.set(true)))
            }),
        TourStep::dialog("complete", "Tour Complete", "The async step loaded data from the GitHub API before displaying.").actions(&[(Dismiss, "Done")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Tour"</TourTrigger>
                <div id="user-card" class="flex items-center justify-center rounded-[10px] border border-border bg-muted px-8 py-4 text-sm font-medium">"User Profile Card"</div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </async_data>

// <custom_spacing>
fn custom_spacing() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("step-1", "Custom spacing", "`TourContent` uses `[--space:--spacing(2)]` here for tighter padding than the default.")
            .actions(&[(Next, "Next")]),
        TourStep::dialog("step-2", "Breakpoint utilities", "You can pair `[--space]` with responsive variants, e.g. `md:[--space:--spacing(6)]`.")
            .actions(&[(Dismiss, "Done")]),
    ];
    view! {
        <Tour steps=steps>
            <TourTrigger>"Open"</TourTrigger>
            <TourContent class="max-w-md [--space:--spacing(2)]!">
                <TourHeader>
                    <TourProgressText />
                    <TourTitle />
                    <TourDescription />
                </TourHeader>
                <TourFooter>
                    <TourPreviousStep />
                    <TourNextStep />
                </TourFooter>
            </TourContent>
        </Tour>
    }
}
// </custom_spacing>

// <events>
fn events() -> impl IntoView {
    let steps = vec![
        TourStep::tooltip("step-1", "#event-1", "First Step", "Watch the event log below as you navigate.").actions(&[(Next, "Next")]),
        TourStep::tooltip("step-2", "#event-2", "Second Step", "Each step change triggers an event.").actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("step-3", "#event-3", "Final Step", "Complete the tour to see the status change.")
            .actions(&[(Prev, "Back"), (Dismiss, "Finish")]),
    ];
    let log = RwSignal::new(Vec::<String>::new());
    let add = move |line: String| log.update(|l| l.push(line));
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4">
            <Tour
                steps=steps
                on_step_change=move |id: &'static str| add(format!("Step changed: {id}"))
                on_status_change=move |status: TourStatus| add(format!("Status: {}", format!("{status:?}").to_lowercase()))
            >
                <TourTrigger>"Start Tour"</TourTrigger>
                <div class="flex flex-wrap gap-2">
                    {[1, 2, 3]
                        .map(|n| {
                            view! {
                                <div id=format!("event-{n}") class="flex items-center justify-center rounded-[8px] border border-border bg-card px-6 py-4 font-medium">
                                    {format!("Step {n}")}
                                </div>
                            }
                        })}
                </div>
                <div class="flex h-32 flex-col gap-1 overflow-y-auto rounded-[8px] border border-border bg-muted p-3 font-mono text-xs text-muted-foreground">
                    <strong>"Event Log:"</strong>
                    {move || {
                        let lines = log.get();
                        if lines.is_empty() {
                            view! { <span>"Start the tour to see events"</span> }.into_any()
                        } else {
                            lines.into_iter().map(|line| view! { <span>{line}</span> }).collect_view().into_any()
                        }
                    }}
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </events>

// <keyboard_navigation>
fn keyboard_navigation() -> impl IntoView {
    let steps = vec![
        TourStep::tooltip("step-1", "#tour-key-1", "Keyboard Navigation", "Press the right arrow key (→) to go to the next step.").actions(&[(Next, "Next")]),
        TourStep::tooltip("step-2", "#tour-key-2", "Go Back", "Press the left arrow key (←) to go back.").actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("step-3", "#tour-key-3", "Close Tour", "Press Escape to close the tour at any time.").actions(&[(Prev, "Back"), (Dismiss, "Finish")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps keyboard_navigation=true>
                <TourTrigger>"Start Tour"</TourTrigger>
                <p class="flex items-center gap-2 text-sm text-muted-foreground [&_svg]:size-4">
                    <Icon d=KEYBOARD />
                    "Use arrow keys to navigate, Escape to close"
                </p>
                <div class="flex flex-wrap gap-2">
                    {[1, 2, 3].map(|n| view! { <div id=format!("tour-key-{n}") class="flex items-center justify-center rounded-[10px] border border-border bg-muted px-8 py-4 text-sm font-medium">{format!("Step {n}")}</div> })}
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </keyboard_navigation>

// <progress>
fn progress_bar() -> impl IntoView {
    let percent = use_tour_progress();
    view! {
        <div class="absolute inset-x-0 bottom-0 h-1 overflow-hidden rounded-b-[10px] bg-muted">
            <div class="h-full bg-primary" style=move || format!("width: {}%", percent.get()) />
        </div>
    }
}

fn progress() -> impl IntoView {
    let steps = vec![
        TourStep::tooltip("step-1", "#progress-1", "Progress Tracking", "Watch the progress bar at the bottom as you navigate.").actions(&[(Next, "Next")]),
        TourStep::tooltip("step-2", "#progress-2", "Halfway There", "The progress bar shows how far along you are.").actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("step-3", "#progress-3", "Almost Done", "One more step to complete the tour.").actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("step-4", "#progress-4", "Complete!", "You have completed all the steps.").actions(&[(Prev, "Back"), (Dismiss, "Finish")]),
    ];
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Tour"</TourTrigger>
                <div class="flex flex-wrap gap-2">
                    {[1, 2, 3, 4]
                        .map(|n| {
                            view! {
                                <div id=format!("progress-{n}") class="flex items-center justify-center rounded-[8px] border border-border bg-card px-6 py-4 font-medium">
                                    {format!("Step {n}")}
                                </div>
                            }
                        })}
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                    {progress_bar()}
                </TourContent>
            </Tour>
        </div>
    }
}
// </progress>

// <skip>
fn skip() -> impl IntoView {
    let steps = vec![
        TourStep::tooltip("step-1", "#tour-item-1", "First Feature", "You can skip this tour at any time using the Skip button.")
            .actions(&[(Dismiss, "Skip"), (Next, "Next")]),
        TourStep::tooltip("step-2", "#tour-item-2", "Second Feature", "Continue or skip to end the tour early.")
            .actions(&[(Dismiss, "Skip"), (Prev, "Back"), (Next, "Next")]),
        TourStep::tooltip("step-3", "#tour-item-3", "Final Feature", "This is the last step of the tour.").actions(&[(Prev, "Back"), (Dismiss, "Finish")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Tour"</TourTrigger>
                <div class="flex flex-wrap gap-2">
                    {[1, 2, 3].map(|n| view! { <div id=format!("tour-item-{n}") class="flex items-center justify-center rounded-[10px] border border-border bg-muted px-8 py-4 text-sm font-medium">{format!("Item {n}")}</div> })}
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </skip>

// <step_types>
fn step_types() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("welcome", "Welcome!", "This tour demonstrates different step types: dialog, tooltip, and floating.").actions(&[(Next, "Start Tour")]),
        TourStep::tooltip("tooltip-step", "#tour-target-element", "Tooltip Step", "This step appears as a tooltip anchored to a specific element.")
            .actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::floating("floating-step", "Floating Step", "This step floats at a fixed position on the screen, independent of any target.")
            .placement(Placement::BottomEnd)
            .actions(&[(Prev, "Back"), (Next, "Next")]),
        TourStep::dialog("complete", "Tour Complete!", "You have seen all the different step types available.").actions(&[(Dismiss, "Done")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Tour"</TourTrigger>
                <div id="tour-target-element" class="flex items-center justify-center rounded-[10px] border border-border bg-muted px-8 py-4 text-sm font-medium">"Target Element"</div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </step_types>

// <wait_for_click>
/// A step that shows, then moves on once its element is clicked.
fn click_step(id: &'static str, target: &'static str, title: &str, description: &str) -> TourStep {
    TourStep::tooltip(id, target, title, description).effect(|step| {
        step.show();
        wait_for_event(step.target(), "click", |_| true, move || step.next())
    })
}

fn wait_for_click() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("intro", "Interactive Tutorial", "This tour will guide you through actions. You must complete each step to proceed.")
            .actions(&[(Next, "Begin")]),
        click_step("click-add", "#btn-add", "Click the Add Button", "Click the \"Add Item\" button to continue."),
        click_step("click-edit", "#btn-edit", "Click the Edit Button", "Now click the \"Edit\" button."),
        click_step("click-delete", "#btn-delete", "Click the Delete Button", "Finally, click the \"Delete\" button."),
        TourStep::dialog("complete", "Well Done!", "You completed all the interactive steps.").actions(&[(Dismiss, "Finish")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Interactive Tour"</TourTrigger>
                <div class="flex flex-wrap gap-2">
                    <Button variant=Variant::Outline size=Size::Sm attr:id="btn-add">"Add Item"</Button>
                    <Button variant=Variant::Outline size=Size::Sm attr:id="btn-edit">"Edit"</Button>
                    <Button variant=Variant::Outline size=Size::Sm attr:id="btn-delete">"Delete"</Button>
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </wait_for_click>

// <wait_for_element>
fn wait_for_element() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("intro", "Dynamic Elements", "This tour demonstrates waiting for elements that appear dynamically.").actions(&[(Next, "Start")]),
        TourStep::tooltip("add-item", "#btn-add-item", "Add an Item", "Click the button to add a new item to the list.").effect(|step| {
            step.show();
            wait_for_event(step.target(), "click", |_| true, move || step.next())
        }),
        TourStep::tooltip("new-item", "[data-item=new]", "New Item Added!", "The tour waited for this element to appear before showing this step.")
            .actions(&[(Next, "Next")])
            .effect(|step| crate::ui::tour::wait_for_element("[data-item=new]", Duration::from_secs(5), move || step.show(), move || step.dismiss())),
        TourStep::dialog("complete", "Tour Complete", "You learned how to use wait_for_element for dynamic content.").actions(&[(Dismiss, "Done")]),
    ];
    let items = RwSignal::new(vec!["Item 1".to_string(), "Item 2".to_string()]);
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Tour"</TourTrigger>
                <div class="flex flex-col gap-2">
                    <Button
                        variant=Variant::Outline
                        size=Size::Sm
                        attr:id="btn-add-item"
                        on:click=move |_| items.update(|i| i.push(format!("Item {}", i.len() + 1)))
                    >
                        <Icon d=PLUS />
                        "Add Item"
                    </Button>
                    <div class="flex flex-col gap-2">
                        {move || {
                            let list = items.get();
                            let len = list.len();
                            list.into_iter()
                                .enumerate()
                                .map(|(i, item)| {
                                    let new = (i + 1 == len && len > 2).then_some("new");
                                    view! { <div data-item=new class="rounded-[10px] border border-border bg-muted/50 px-4 py-3 text-sm">{item}</div> }
                                })
                                .collect_view()
                        }}
                    </div>
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </wait_for_element>

// <wait_for_input>
fn looks_like_email(value: &str) -> bool {
    let (name, domain) = value.split_once('@').unwrap_or_default();
    !name.is_empty() && !value.contains(char::is_whitespace) && domain.split_once('.').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
}

fn input_value(el: &web_sys::Element) -> String {
    el.dyn_ref::<web_sys::HtmlInputElement>().map(|i| i.value()).unwrap_or_default()
}

fn wait_for_input() -> impl IntoView {
    let steps = vec![
        TourStep::dialog("intro", "Form Tutorial", "Learn how to fill out the form by following the guided steps.").actions(&[(Next, "Start")]),
        TourStep::tooltip("enter-name", "#input-name", "Enter Your Name", "Type your name in the input field to continue.").effect(|step| {
            step.show();
            wait_for_event(step.target(), "input", |el| input_value(el).trim().len() >= 2, move || step.next())
        }),
        TourStep::tooltip("enter-email", "#input-email", "Enter Your Email", "Now enter a valid email address.").effect(|step| {
            step.show();
            wait_for_event(step.target(), "input", |el| looks_like_email(&input_value(el)), move || step.next())
        }),
        // The whole row, so the step outlines the box and its label together.
        TourStep::tooltip("check-terms", "[data-slot=field]:has(#checkbox-terms)", "Accept Terms", "Check the checkbox to accept the terms.").effect(|step| {
            step.show();
            let checked = |row: &web_sys::Element| {
                row.query_selector("#checkbox-terms").ok().flatten().and_then(|b| b.dyn_into::<web_sys::HtmlInputElement>().ok()).is_some_and(|b| b.checked())
            };
            wait_for_event(step.target(), "change", checked, move || step.next())
        }),
        TourStep::dialog("complete", "Form Complete!", "You have successfully filled out the form.").actions(&[(Dismiss, "Done")]),
    ];
    view! {
        <div class="flex flex-col gap-4">
            <Tour steps=steps>
                <TourTrigger>"Start Form Tutorial"</TourTrigger>
                <div class="flex max-w-xs flex-col gap-4 rounded-[10px] border border-border bg-muted/50 p-4">
                    <Field>
                        <FieldLabel html_for="input-name">"Name"</FieldLabel>
                        <Input attr:id="input-name" attr:placeholder="Enter your name" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="input-email">"Email"</FieldLabel>
                        <Input attr:id="input-email" attr:r#type="email" attr:placeholder="Enter your email" />
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="checkbox-terms" />
                        <FieldLabel html_for="checkbox-terms">"I accept the terms and conditions"</FieldLabel>
                    </Field>
                </div>
                <TourContent>
                    <TourHeader>
                        <TourProgressText />
                        <TourTitle />
                        <TourDescription />
                    </TourHeader>
                    <TourActions />
                </TourContent>
            </Tour>
        </div>
    }
}
// </wait_for_input>
