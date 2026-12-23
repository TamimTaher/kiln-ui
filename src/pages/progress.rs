use crate::site::Doc;
use crate::ui::progress::*;
use crate::ui::slider::Slider;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "progress",
    group: "Feedback",
    title: "Progress",
    icon: crate::icons::NAV_PROGRESS,
    summary: "A progress bar that fills from the value you pass, for uploads and numbered steps, with an optional label and percent.",
    intro: "A progress bar shows how far a task with a known end has gotten: an upload, an import, the third of five setup steps. It fills from the value you pass and redraws when that number changes. It never watches the request itself. When there's no number to report, a Spinner is the honest choice. For a ring that fits a tight corner, use Circular Progress, and when people should set the number themselves, a Slider.",
    file: "src/ui/progress.rs",
    source: include_str!("../ui/progress.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::progress::*;

view! { <Progress aria_label="Loading" value=33.0 /> }"#,
    a11y: "Progress is the element with the progressbar role, and it carries `aria-valuenow`, `aria-valuemin`, `aria-valuemax` and an `aria-valuetext` such as 56%. ProgressLabel names the bar through `aria-labelledby`, and ProgressValue is hidden from screen readers, since the value text already says the same. When the design has no visible label, pass `aria_label` to Progress instead.",
    keys: &[],
    demos: &[
        ("animated", "Animated", "The bar and its number ease to the slider value. Assistive technology receives the actual value immediately."),
        ("label", "Label", "An upload bar at 56%, with ProgressLabel reading Upload progress on one side and ProgressValue printing the percent on the other, both inside Progress. Use it when the page runs more than one task, or the bar sits far from the thing it measures. The label also becomes the bar's name for screen readers."),
        ("controlled", "Controlled", "A bar at 50% with a Slider under it that writes into the same signal, so dragging the thumb moves the fill. The slider stands in for the real source. In an app, `value` comes from an upload's progress events or from the step a setup flow is on. Reach for this pattern whenever the work can report how far it has gotten."),
        ("rtl", "RTL", "The progress bar fills from the right, with a localized label and number in Arabic or Hebrew."),
    ],
    demo_source: include_str!("progress.rs"),
    render,
    api: &[
        (
            "Progress",
            &[
                ("value", "MaybeProp<f64>", "None", "How far the work has gotten, from `min` to `max`. `None` pulses a full bar."),
                ("min", "f64", "0.0", "The start of the scale."),
                ("max", "f64", "100.0", "The end of the scale."),
                ("aria_label", "Option<String>", "None", "Names the bar when there's no ProgressLabel."),
                ("animated", "bool", "false", "Eases fill width and counts the visible percent."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("ProgressLabel", &[("class", "String", "\"\"", "Extra classes.")]),
        ("ProgressValue", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, label, controlled, rtl);

// <hero>
fn hero() -> impl IntoView {
    let progress = RwSignal::new(13.0);
    set_timeout(move || progress.set(66.0), std::time::Duration::from_millis(500));
    view! { <Progress aria_label="Loading" class="w-[60%]" value=progress /> }
}
// </hero>

// <label>
fn label() -> impl IntoView {
    view! {
        <Progress class="w-full max-w-sm" value=56.0>
            <ProgressLabel>"Upload progress"</ProgressLabel>
            <ProgressValue />
        </Progress>
    }
}
// </label>

// <controlled>
fn controlled() -> impl IntoView {
    let value = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4">
            <Progress aria_label="Loading" class="w-full" value=Signal::derive(move || value.get().first().copied()) />
            <Slider label="Progress" value=value />
        </div>
    }
}
// </controlled>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <Progress class="w-full max-w-sm" value=56.0 attr:dir="rtl">
            <ProgressLabel>{lang.text("تقدم الرفع", "התקדמות ההעלאה")}</ProgressLabel>
            <span class="ms-auto text-sm tabular-nums" aria-hidden="true">{lang.text("٥٦٪", "56%")}</span>
        </Progress>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    let value = RwSignal::new(vec![42.0]);
    view! {
        <div class="grid w-full max-w-sm gap-5">
            <Progress animated=true value=Signal::derive(move || value.get()[0])>
                <ProgressLabel>"Upload"</ProgressLabel><ProgressValue />
            </Progress>
            <Slider label="Set upload progress" value=value />
        </div>
    }
}
// </animated>
