use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent};
use crate::ui::carousel::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "carousel",
    group: "Media",
    title: "Carousel",
    icon: crate::icons::NAV_CAROUSEL,
    summary: "A row of slides with Previous and Next buttons, swipe and arrow keys, for galleries, quotes and onboarding.",
    intro: "A carousel shows one slide, or a few, from a longer row, with Previous and Next buttons to move along it and a swipe on touch screens. Reach for it for a product gallery, customer quotes or a short onboarding sequence, where the slides are alike and nobody needs to see them all at once. The track measures its slides and snaps to them in its own code, with no carousel library. When each panel has a name people jump between, use Tabs. Content that people must read in full belongs in a list or a grid, where nothing hides behind a button.",
    file: "src/ui/carousel.rs",
    source: include_str!("../ui/carousel.rs"),
    depends: &["button", "sliding-number"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::card::{Card, CardContent};
use crate::ui::carousel::*;

view! {
    <Carousel class="w-full max-w-[12rem] sm:max-w-xs">
        <CarouselContent>
            {(1..=5).map(|n| view! {
                <CarouselItem>
                    <div class="p-1">
                        <Card>
                            <CardContent class="flex aspect-square items-center justify-center p-6">
                                <span class="text-4xl font-semibold">{n}</span>
                            </CardContent>
                        </Card>
                    </div>
                </CarouselItem>
            }).collect_view()}
        </CarouselContent>
        <CarouselPrevious />
        <CarouselNext />
    </Carousel>
}"#,
    a11y: "Give the carousel a descriptive `label`, such as Customer quotes. Each slide is named by its position. The track and arrow buttons are keyboard focusable. In a finite carousel, arrows announce when they are unavailable and keep focus at either end.",
    keys: &[
        ("Tab", "Moves focus through the track, slide controls, and navigation buttons. Focusing a control reveals its slide."),
        ("Shift+Tab", "Moves focus to the previous focusable element."),
        ("Enter", "When focus is on Previous or Next, moves one slide back or forward."),
        ("Space", "When focus is on Previous or Next, moves one slide back or forward."),
        ("ArrowRight", "When focus is in a horizontal carousel, outside a text field, moves to the next slide, or to the previous one when `rtl` is set."),
        ("ArrowLeft", "When focus is in a horizontal carousel, outside a text field, moves to the previous slide, or to the next one when `rtl` is set."),
        ("ArrowDown", "When focus is in a vertical carousel, outside a text field, moves to the next slide."),
        ("ArrowUp", "When focus is in a vertical carousel, outside a text field, moves to the previous slide."),
    ],
    demos: &[
        ("animated", "Animated", "The selected slide stays full size. Two scaled neighbors peek out, the indicator stretches between stops, and the counter rolls to the new number."),
        ("size", "Size", "Show two slides in a compact track and three when the track has room. `CarouselAlign::Start` aligns slides to the leading edge."),
        ("spacing", "Spacing", "Set `gap` to adjust the space between slides. Both the track and its items use the same value."),
        ("orientation", "Orientation", "`orientation` set to Vertical turns the track into a column 270 pixels tall, with each CarouselItem at half of it, so two cards show at a time. Previous and Next move above and below, their chevrons turned to point up and down. The height on CarouselContent is what the slides are sized against, so a vertical carousel needs one. Use it for a short rail beside a detail view."),
        ("options", "Looping", "Set `looping` to wrap at either end with the arrows, keyboard, or a swipe. Use `align` to choose where slides stop."),
        ("api", "API", "A CarouselApi made by the demo and passed as `api`, and the caption under the carousel reads its `selected()` and `count()` to show Slide 2 of 5. The caption is the page's own markup, so word it however the page speaks. Reach for the API when something outside the carousel must follow it, such as a caption, a thumbnail strip or a step counter."),
        ("events", "Selection events", "`on_select` reports the zero-based stop when the selection changes. This example shows which slide was selected and how many changes occurred."),
        ("indicators", "Indicators", "Five dots under the slides, one button per place the carousel can stop, each named Go to slide 1 to 5 and calling `scroll_to` with its index. The current dot gets `aria-current` and a brighter fill. Reach for dots when the slides are few and people want to jump between them, such as the photos of one product."),
        ("plugin", "Autoplay", "Slides advance every two seconds while rotation is enabled and the tab is visible. Hover pauses rotation. Focusing the track or swiping stops it. Start and pause rotation with the playback button."),
        ("multiple", "Multiple", "Show one, two, or three slides according to the available track width. The arrows stay available at every size."),
        ("rtl", "RTL", "Browse five slides with Arabic-Indic digits in Arabic and Western digits in Hebrew. ArrowLeft brings in the next slide."),
    ],
    demo_source: include_str!("carousel.rs"),
    render,
    api: &[
        (
            "Carousel",
            &[
                ("orientation", "CarouselOrientation", "Horizontal", "Horizontal, or Vertical with a height on CarouselContent."),
                ("align", "CarouselAlign", "Center", "Where a slide comes to rest: Center or Start."),
                ("rtl", "bool", "false", "Set an explicit right-to-left direction, or inherit direction from an ancestor."),
                ("looping", "bool", "false", "Wraps at either end when there are multiple stops."),
                ("gap", "String", "1rem", "The amount of space between slides."),
                ("api", "Option<CarouselApi>", "None", "Your handle: `selected()`, `count()`, `scroll_to()`, `scroll_prev()`, `scroll_next()`, `play()`, `stop()`, `is_playing()`."),
                ("on_select", "Option<Callback<usize>>", "None", "Runs after the selected stop changes, with a zero-based index."),
                ("autoplay", "Option<u32>", "None", "Milliseconds between slides, until a swipe or `stop()`."),
                ("label", "String", "\"Carousel\"", "The region's name: what the slides hold."),
                ("scale", "Option<f64>", "None", "Scales neighboring slides during snaps and drags."),
                ("visible", "Option<usize>", "None", "With scale, keeps this many neighbors in front of the remaining slides."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        ("CarouselContent", &[("class", "String", "\"\"", "Extra classes for the track, such as a height or a gap's negative margin.")]),
        ("CarouselItem", &[("class", "String", "\"\"", "Extra classes, such as a basis or a gap's padding.")]),
        ("CarouselDots / CarouselCounter", &[]),
        ("CarouselPrevious and CarouselNext", &[
            ("label", "Option<String>", "Previous slide / Next slide", "The button's accessible name."),
            ("overlay", "bool", "false", "Place the arrow over the edge of the track."),
            ("class", "String", "\"\"", "Extra classes for the button's wrapper."),
        ]),
    ],
};

demos!(hero, animated, size, spacing, orientation, options, api, events, indicators, plugin, multiple, rtl);

/// A square card with a number in it.
fn slide(label: String, text: &'static str, square: bool) -> impl IntoView {
    view! {
        <div class=if square { "p-1" } else { "h-full p-1" }>
            <Card class=if square { "aspect-square py-0" } else { "h-full py-0" }>
                <CardContent class="flex min-h-0 flex-1 items-center justify-center px-2 py-2">
                    <span class=format!("font-semibold {text}")>{label}</span>
                </CardContent>
            </Card>
        </div>
    }
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Carousel class="max-w-sm" label="Numbered slides">
            <CarouselContent>
                {(1..=5).map(|n| view! { <CarouselItem>{slide(n.to_string(), "text-4xl", true)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </hero>

// <size>
fn size() -> impl IntoView {
    view! {
        <Carousel align=CarouselAlign::Start class="max-w-lg" label="Slides of different widths">
            <CarouselContent>
                {(1..=5).map(|n| view! { <CarouselItem class="basis-1/2 @min-[23rem]/carousel-content:basis-1/3">{slide(n.to_string(), "text-3xl", true)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </size>

// <spacing>
fn spacing() -> impl IntoView {
    view! {
        <Carousel class="max-w-lg" gap="4px" label="Slides with a 4 pixel gap">
            <CarouselContent>
                {(1..=5).map(|n| view! { <CarouselItem class="basis-1/2 @min-[23rem]/carousel-content:basis-1/3">{slide(n.to_string(), "text-2xl", true)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </spacing>

// <orientation>
fn orientation() -> impl IntoView {
    view! {
        <Carousel align=CarouselAlign::Start class="max-w-xs" orientation=CarouselOrientation::Vertical gap="4px" label="Vertical slides">
            <CarouselContent class="h-[274px]">
                {(1..=5).map(|n| view! { <CarouselItem class="basis-1/2">{slide(n.to_string(), "text-3xl", false)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </orientation>

// <options>
fn options() -> impl IntoView {
    view! {
        <Carousel looping=true align=CarouselAlign::Start class="max-w-sm" label="Looping slides">
            <CarouselContent>
                {(1..=5).map(|n| view! { <CarouselItem>{slide(n.to_string(), "text-4xl", true)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </options>

// <api>
fn api() -> impl IntoView {
    let api = CarouselApi::new();
    view! {
        <div class="mx-auto w-full min-w-0 max-w-sm">
            <Carousel api=api label="Slides with a position counter">
                <CarouselContent>
                    {(1..=5)
                        .map(|n| view! {
                            <CarouselItem>
                                <Card class="m-px py-0">
                                    <CardContent class="flex aspect-square items-center justify-center p-6">
                                        <span class="text-4xl font-semibold">{n}</span>
                                    </CardContent>
                                </Card>
                            </CarouselItem>
                        })
                        .collect_view()}
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
            <div class="py-2 text-center text-sm text-muted-foreground" role="status">
                {move || (api.count() > 0).then(|| format!("Slide {} of {}", api.selected() + 1, api.count()))}
            </div>
        </div>
    }
}
// </api>

// <events>
fn events() -> impl IntoView {
    let selected = RwSignal::new(0usize);
    let changes = RwSignal::new(0usize);
    view! {
        <div class="mx-auto grid w-full min-w-0 max-w-sm gap-3">
            <Carousel label="Slides with selection events" on_select=move |index: usize| {
                selected.set(index + 1);
                changes.update(|total| *total += 1);
            }>
                <CarouselContent>
                    {(1..=3).map(|n| view! { <CarouselItem>{slide(n.to_string(), "text-4xl", true)}</CarouselItem> }).collect_view()}
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
            <p role="status" class="text-center text-sm text-muted-foreground">
                {move || if changes.get() == 0 { "Move to a slide to see a selection event.".to_owned() }
                    else { format!("Slide {} selected · {} changes", selected.get(), changes.get()) }}
            </p>
        </div>
    }
}
// </events>

// <indicators>
fn indicators() -> impl IntoView {
    let api = CarouselApi::new();
    view! {
        <div class="flex w-full min-w-0 max-w-sm flex-col items-center gap-3">
            <Carousel api=api label="Slides with jump controls">
                <CarouselContent>
                    {(1..=5).map(|n| view! { <CarouselItem>{slide(n.to_string(), "text-4xl", true)}</CarouselItem> }).collect_view()}
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
            // One dot per place the carousel can stop.
            <div class="flex flex-wrap justify-center gap-1" role="group" aria-label="Choose a slide">
                {move || {
                    (0..api.count())
                        .map(|i| view! {
                            <button
                                type="button"
                                aria-current=move || (api.selected() == i).then_some("true")
                                aria-label=format!("Go to slide {}", i + 1)
                                class="group grid size-6 cursor-pointer place-items-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring"
                                data-current=move || (api.selected() == i).then_some("")
                                on:click=move |_| api.scroll_to(i)
                            >
                                <span class="size-2 rounded-full bg-muted-foreground group-data-current:size-3 group-data-current:bg-foreground"></span>
                            </button>
                        })
                        .collect_view()
                }}
            </div>
        </div>
    }
}
// </indicators>

// <plugin>
fn plugin() -> impl IntoView {
    let api = CarouselApi::new();
    view! {
        <div class="flex w-full min-w-0 max-w-sm flex-col items-center gap-2">
            <Button
                attr:aria-label=move || if api.is_playing() { "Stop slide rotation" } else { "Start slide rotation" }
                on:click=move |_| if api.playing_untracked() { api.stop() } else { api.play() }
                size=Size::IconSm
                variant=Variant::Outline
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d=move || if api.is_playing() { crate::icons::PAUSE } else { crate::icons::PLAY } />
                </svg>
            </Button>
            <Carousel api=api autoplay=2000 label="Automatically rotating slides">
                <CarouselContent>
                    {(1..=5).map(|n| view! { <CarouselItem>{slide(n.to_string(), "text-4xl", true)}</CarouselItem> }).collect_view()}
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
        </div>
    }
}
// </plugin>

// <multiple>
fn multiple() -> impl IntoView {
    view! {
        <Carousel align=CarouselAlign::Start class="mx-auto max-w-lg" label="Responsive number of slides">
            <CarouselContent>
                {(1..=5).map(|n| view! { <CarouselItem class="@min-[18rem]/carousel-content:basis-1/2 @min-[23rem]/carousel-content:basis-1/3">{slide(n.to_string(), "text-3xl", true)}</CarouselItem> }).collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </multiple>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    let slides = [
        lang.text("١", "1"), lang.text("٢", "2"), lang.text("٣", "3"),
        lang.text("٤", "4"), lang.text("٥", "5"),
    ];
    view! {
        <div class="contents" dir="rtl">
            <Carousel class="max-w-sm" rtl=true label=lang.text("معرض الشرائح", "מצגת שקופיות")>
                <CarouselContent>
                    {slides.map(|number| view! {
                        <CarouselItem attr:aria-label=lang.text(format!("{number} من ٥"),format!("{number} מתוך 5"))>
                            <div class="p-1">
                                <div class="flex aspect-square items-center justify-center rounded-[14px] border bg-card p-6 text-4xl font-semibold">{number}</div>
                            </div>
                        </CarouselItem>
                    }).collect_view()}
                </CarouselContent>
                <CarouselPrevious label=lang.text("الشريحة السابقة", "השקופית הקודמת") />
                <CarouselNext label=lang.text("الشريحة التالية", "השקופית הבאה") />
            </Carousel>
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Carousel scale=0.8 visible=2 looping=true align=CarouselAlign::Center class="w-full max-w-sm">
            <CarouselContent class="min-h-28">
                {(["Draft", "Review", "Publish", "Measure", "Refresh"]).map(|phase| view! {
                    <CarouselItem class="basis-2/3">
                        <div class="grid min-h-28 place-content-center rounded-xl border border-border bg-card text-sm font-medium">{phase}</div>
                    </CarouselItem>
                }).into_iter().collect_view()}
            </CarouselContent>
            <div class="mt-3 grid justify-items-center gap-1">
                <CarouselDots />
                <CarouselCounter />
            </div>
            <CarouselPrevious overlay=true />
            <CarouselNext overlay=true />
        </Carousel>
    }
}
// </animated>
