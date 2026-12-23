use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::comparison::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "comparison",
    group: "Media",
    title: "Comparison",
    icon: crate::icons::NAV_COMPARISON,
    summary: "Two images or layouts in one frame, split by a divider people drag, hover or move with the arrow keys. A before and after slider.",
    intro: "Comparison stacks two versions of the same picture in one frame and splits them with a divider, so moving it reveals more of one and less of the other. Reach for it when the difference is the point: a photo edit, a restored scan, a screen before and after a redesign. To show two pictures one after the other instead, use a Carousel, where each gets the whole frame.",
    file: "src/ui/comparison.rs",
    source: include_str!("../ui/comparison.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::comparison::*;

view! {
    <Comparison class="aspect-video max-w-lg rounded-[14px]">
        <ComparisonItem position=ComparisonSide::Start>
            <img alt="Before: the valley in black and white" class="size-full object-cover grayscale" src="/valley.jpg" />
        </ComparisonItem>
        <ComparisonItem position=ComparisonSide::End>
            <img alt="After: the valley in color" class="size-full object-cover" src="/valley.jpg" />
        </ComparisonItem>
        <ComparisonHandle />
    </Comparison>
}"#,
    a11y: "ComparisonHandle is a focusable slider from 0 to 100, labeled Divider position unless you pass `label`, and a screen reader reads its value as a percentage, such as 25%. Give it a label that names the two versions, as the Content demo does. Both layers stay in the page however much the divider hides, so each image's alt should say which version it is. The arrow keys move the divider the way they point, so in right-to-left text ArrowRight lowers the value.",
    keys: &[
        ("Tab", "Moves focus to the handle."),
        ("ArrowRight", "Moves the divider right by `step`, 1 percent unless you set it. Hold Shift to move ten times as far."),
        ("ArrowLeft", "Moves the divider left by `step`. Hold Shift to move ten times as far."),
        ("ArrowUp", "Moves the divider one step toward the end edge. Hold Shift to move ten times as far."),
        ("ArrowDown", "Moves the divider one step toward the start edge. Hold Shift to move ten times as far."),
        ("PageUp", "Moves the divider ten steps toward the end edge."),
        ("PageDown", "Moves the divider ten steps toward the start edge."),
        ("Home", "Moves the divider to the start edge, which shows only the end layer."),
        ("End", "Moves the divider to the end edge, which shows only the start layer."),
    ],
    demos: &[
        ("labels", "Before and after labels", "A Before chip sits in the top start corner of the black and white layer and an After chip in the top end corner of the color one, so each names the side it is on and slides out of view with its layer as the divider passes. The handle's label says what it compares. Use it whenever the two versions aren't obvious at a glance."),
        ("hover", "Hover", "With `mode` set to Hover, the divider follows the mouse across the photo with no press, and the grip shows only while the handle has keyboard focus. A finger still drags, since a touch screen has no hover. Pick it for a quick scan of a color grade, and keep the default Drag mode when people need to stop at an exact spot."),
        ("custom_handle", "Custom handle", "Children of ComparisonHandle replace the default line and grip, here with a thin rule and a round frosted knob around a two-way chevron, and `default_value` starts the divider at 35. The handle still places itself, takes the keys and stays a slider. Draw your own focus style with the group-focus-visible/comparison-handle: variant, as the knob does, since the default ring belongs to the default grip."),
        ("controlled", "Controlled", "The position lives in the demo's signal, passed as `value`, and five buttons under the photo set it to 0, 25, 50, 75 or 100 percent, beside a readout of the current value. Control it to tie the divider to the rest of the page, such as stops for a guided tour of an edit."),
        ("content", "Content", "The layers hold layout instead of photos: a dashed wireframe of a card on the start side and the finished card on the end side, laid out alike in a 4:3 frame so the divider lines them up. The handle's label names what it compares. The card's Open preview label is a styled span, since the layers ignore the pointer and a real button there couldn't be clicked."),
    ],
    demo_source: include_str!("comparison.rs"),
    render,
    api: &[
        (
            "Comparison",
            &[
                ("value", "Option<RwSignal<f64>>", "None", "The divider's position, in percent from the start edge, held in your signal."),
                ("default_value", "f64", "50", "Where the divider starts, when `value` isn't given."),
                ("mode", "ComparisonMode", "Drag", "Drag moves the divider while pressed; Hover follows a mouse. Touch drags in both."),
                ("step", "f64", "1", "How far an arrow key moves the divider, in percent."),
                ("class", "String", "\"\"", "Extra classes, such as an aspect ratio and a radius."),
            ],
        ),
        ("ComparisonItem", &[("position", "ComparisonSide", "—", "Start (left in left-to-right text) or End."), ("class", "String", "\"\"", "Extra classes.")]),
        ("ComparisonHandle", &[("label", "String", "\"Divider position\"", "The slider's name: what the two layers are."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, labels, hover, custom_handle, controlled, content);

fn photo(src: &'static str, alt: &'static str, class: &'static str) -> impl IntoView {
    view! { <img alt=alt class=format!("size-full object-cover {class}") draggable="false" height="800" src=src width="1200" /> }
}

const VALLEY: &str = "https://images.unsplash.com/photo-1469474968028-56623f02e42e?w=1200&q=80";

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Comparison class="aspect-video max-w-lg rounded-[14px]">
            <ComparisonItem position=ComparisonSide::Start>{photo(VALLEY, "Before: the valley in black and white", "grayscale")}</ComparisonItem>
            <ComparisonItem position=ComparisonSide::End>{photo(VALLEY, "After: the valley in colour", "")}</ComparisonItem>
            <ComparisonHandle />
        </Comparison>
    }
}
// </hero>

// <labels>
fn labels() -> impl IntoView {
    view! {
        <Comparison class="aspect-video max-w-lg rounded-[14px]">
            <ComparisonItem position=ComparisonSide::Start>
                <span class="absolute start-3 top-3 z-10 rounded-md bg-background/80 px-2 py-1 text-xs font-medium text-foreground backdrop-blur-sm">"Before"</span>
                {photo(VALLEY, "The valley in black and white", "grayscale")}
            </ComparisonItem>
            <ComparisonItem position=ComparisonSide::End>
                <span class="absolute end-3 top-3 z-10 rounded-md bg-background/80 px-2 py-1 text-xs font-medium text-foreground backdrop-blur-sm">"After"</span>
                {photo(VALLEY, "The valley in color", "")}
            </ComparisonItem>
            <ComparisonHandle label="Before and after" />
        </Comparison>
    }
}
// </labels>

// <hover>
fn hover() -> impl IntoView {
    let src = "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=1200&q=80";
    view! {
        <Comparison class="aspect-video max-w-lg rounded-[14px]" mode=ComparisonMode::Hover>
            <ComparisonItem position=ComparisonSide::Start>{photo(src, "Before: flat and dim, straight from the camera", "brightness-75 contrast-75 saturate-50")}</ComparisonItem>
            <ComparisonItem position=ComparisonSide::End>{photo(src, "After: graded, the sunset's colours back", "")}</ComparisonItem>
            <ComparisonHandle />
        </Comparison>
    }
}
// </hover>

// <custom_handle>
fn custom_handle() -> impl IntoView {
    let src = "https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=1200&q=80";
    view! {
        <Comparison class="aspect-video max-w-lg rounded-[14px]" default_value=35.0>
            <ComparisonItem position=ComparisonSide::Start>{photo(src, "Before: the lake under a blur", "scale-105 blur-sm")}</ComparisonItem>
            <ComparisonItem position=ComparisonSide::End>{photo(src, "After: the lake in focus", "")}</ComparisonItem>
            <ComparisonHandle>
                <span class="absolute inset-0 mx-auto w-px bg-background/80"></span>
                <span class="relative flex size-9 items-center justify-center rounded-full border-2 border-background bg-background/30 text-background shadow-md backdrop-blur-sm group-focus-visible/comparison-handle:ring-[3px] group-focus-visible/comparison-handle:ring-ring/50">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4">
                        <path d=crate::icons::CHEVRONS_LEFT_RIGHT />
                    </svg>
                </span>
            </ComparisonHandle>
        </Comparison>
    }
}
// </custom_handle>

// <controlled>
fn controlled() -> impl IntoView {
    let src = "https://images.unsplash.com/photo-1441974231531-c6227db76b6e?w=1200&q=80";
    let value = RwSignal::new(25.0);
    view! {
        <div class="flex w-full max-w-lg flex-col gap-3">
            <Comparison class="aspect-video rounded-[14px]" value=value>
                <ComparisonItem position=ComparisonSide::Start>{photo(src, "Before: the forest at dusk", "brightness-50 hue-rotate-30")}</ComparisonItem>
                <ComparisonItem position=ComparisonSide::End>{photo(src, "After: the forest in daylight", "")}</ComparisonItem>
                <ComparisonHandle />
            </Comparison>
            <div class="flex items-center justify-between gap-2">
                <span class="font-mono text-xs tabular-nums text-muted-foreground">{move || format!("{}%", value.get().round())}</span>
                <div class="flex gap-1">
                    {[0.0, 25.0, 50.0, 75.0, 100.0]
                        .map(|stop| view! {
                            <Button on:click=move |_| value.set(stop) size=Size::Xs variant=Variant::Outline>
                                {format!("{stop}%")}
                            </Button>
                        })
                        .collect_view()}
                </div>
            </div>
        </div>
    }
}
// </controlled>

// <content>
fn content() -> impl IntoView {
    let dash = "rounded border-2 border-dashed border-foreground/25";
    view! {
        <Comparison class="aspect-[4/3] max-w-md rounded-[14px] border bg-background">
            <ComparisonItem class="bg-muted p-6" position=ComparisonSide::Start>
                <div class="flex h-full flex-col items-center justify-center gap-3 rounded-[10px] border-2 border-dashed border-foreground/25 p-6">
                    <div class="size-12 rounded-full border-2 border-dashed border-foreground/25"></div>
                    <div class=format!("h-5 w-3/5 {dash}")></div>
                    <div class=format!("h-3 w-4/5 {dash}")></div>
                    <div class=format!("h-3 w-3/5 {dash}")></div>
                    <div class="mt-2 h-9 w-32 rounded-md border-2 border-dashed border-foreground/25"></div>
                </div>
            </ComparisonItem>
            <ComparisonItem class="bg-background p-6" position=ComparisonSide::End>
                <div class="flex h-full flex-col items-center justify-center gap-3 rounded-[10px] border bg-card p-6 text-center shadow-sm">
                    <img alt="" class="size-12 rounded-full object-cover" draggable="false" height="48" src="https://github.com/shadcn.png" width="48" />
                    <p class="text-lg font-semibold leading-5">"Ship on Friday"</p>
                    <p class="text-balance text-sm text-muted-foreground">"Every preview deploys on its own URL, and the team signs off in the pull request."</p>
                    <span class="mt-2 inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground">"Open preview"</span>
                </div>
            </ComparisonItem>
            <ComparisonHandle label="Wireframe or finished card" />
        </Comparison>
    }
}
// </content>
