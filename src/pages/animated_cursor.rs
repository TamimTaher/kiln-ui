use crate::icons;
use crate::site::Doc;
use crate::ui::animated_cursor::*;
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "animated-cursor",
    group: "Effects",
    title: "Animated Cursor",
    icon: crate::icons::NAV_ANIMATED_CURSOR,
    summary: "A dot that replaces the pointer inside one area, with a label easing after it. Touch screens and reduced motion skip it.",
    intro: "Inside one area, an animated cursor hides the system pointer and draws its own: a dot that sits exactly on the pointer, and if you want one, a label, a ring or a glow that eases after it. Use it where the pointer is part of the effect, on a hero, a portfolio piece or a drawing surface, and keep it away from the forms and tables people work in. To show where other people are pointing, place a Cursor at their position instead.",
    file: "src/ui/animated_cursor.rs",
    source: include_str!("../ui/animated_cursor.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::animated_cursor::*;

view! {
    <AnimatedCursor class="flex h-64 items-center justify-center rounded-[14px] border">
        <p>"Hover over this area"</p>
        <Cursor />
        <CursorFollow>
            <span class="rounded-full bg-primary px-2.5 py-1 text-xs text-primary-foreground">"Following"</span>
        </CursorFollow>
    </AnimatedCursor>
}"#,
    a11y: "Both parts carry aria-hidden and ignore the pointer, so screen readers skip them and every click lands on the content underneath. Keyboard focus and focus rings are untouched. The area does take away the system cursor, including one someone has enlarged in their system settings, so it keeps that cursor for people who prefer reduced motion or use forced colors, and touch input never starts the effect. Limit the area to the one section that needs it.",
    keys: &[],
    demos: &[
        ("interactive", "Interactive", "A card about a quarterly report, with Reply, Archive and Star buttons and a link, and a dot on the pointer with a ring that follows it through a 250ms transition. Over any of those controls the area sets `data-interactive`, and classes under group-data-interactive/animated-cursor: shrink the dot away while the ring grows and fills. Use it when the area holds controls and the cursor should mark what can be clicked."),
        ("label", "Label", "A mock editor layout of blank panels, where the pointer becomes an arrow icon and a name tag reading Ava follows it. Cursor centers its children on the pointer, so the icon is shifted by half its size to put its tip on the hotspot. CursorFollow keeps the tag at the default BottomEnd, 14 pixels away through `side_offset`. Pick it for a walkthrough of a shared editor."),
        ("align", "Align", "Four areas, each with a label at a different `align`: Top, End, Bottom and Start, 10 pixels from the pointer. Start and End follow the reading direction, so on a right-to-left page End sits to the pointer's left. Near an edge the label is clipped by the area rather than widening the page, so choose the side that keeps it in view."),
        ("trail", "Trail", "A card titled Slow light, where a blurred glow drifts after the dot and settles where the pointer stops. The glow is a CursorFollow set to Center, with --cursor-follow-duration at 900ms for a loose trail. Both text lines are raised with z-30, above the glow, so it never washes out what people read."),
    ],
    demo_source: include_str!("animated_cursor.rs"),
    render,
    api: &[
        ("AnimatedCursor", &[("class", "String", "\"\"", "Extra classes: the area's look.")]),
        ("Cursor", &[("class", "String", "\"\"", "Extra classes; a size or a color replaces the dot's."), ("children", "Option<Children>", "None", "Your own cursor, in place of the dot.")]),
        ("CursorFollow", &[("align", "CursorAlign", "BottomEnd", "Where it sits around the pointer."), ("side_offset", "Option<f64>", "16", "The gap to the pointer, in pixels."), ("class", "String", "\"\"", "Extra classes, such as --cursor-follow-duration.")]),
    ],
};

demos!(hero, interactive, label, align, trail);

fn glyph(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=class><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <AnimatedCursor class="flex aspect-square w-full max-w-sm items-center justify-center rounded-[14px] border bg-card">
            <p class="text-sm text-muted-foreground">"Hover over this area"</p>
            <Cursor />
            <CursorFollow>
                <span class="block rounded-full bg-primary px-2.5 py-1 text-xs font-medium text-primary-foreground">"Following"</span>
            </CursorFollow>
        </AnimatedCursor>
    }
}
// </hero>

// <interactive>
fn interactive() -> impl IntoView {
    view! {
        <AnimatedCursor class="flex w-full max-w-sm flex-col gap-4 rounded-[14px] border bg-card p-6">
            <div class="flex flex-col gap-1">
                <p class="text-sm font-medium">"Quarterly report is ready"</p>
                <p class="text-sm text-muted-foreground">"Point at a button or the link: the ring grows and fills."</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Button size=Size::Sm>{glyph(icons::REPLY, "size-4")}"Reply"</Button>
                <Button size=Size::Sm variant=Variant::Outline>{glyph(icons::ARCHIVE, "size-4")}"Archive"</Button>
                <Button attr:aria-label="Star" size=Size::IconSm variant=Variant::Ghost>{glyph(icons::STAR, "size-4")}</Button>
            </div>
            <a class="text-sm text-primary underline-offset-4 hover:underline" href="#report">"Open the full report"</a>
            <Cursor class="size-2 rounded-full bg-foreground group-data-interactive/animated-cursor:scale-0" />
            <CursorFollow
                align=CursorAlign::Center
                class="size-9 rounded-full border border-foreground/40 [--cursor-follow-duration:250ms] group-data-interactive/animated-cursor:scale-150 group-data-interactive/animated-cursor:border-primary group-data-interactive/animated-cursor:bg-primary/15"
            />
        </AnimatedCursor>
    }
}
// </interactive>

// <label>
fn label() -> impl IntoView {
    view! {
        <AnimatedCursor class="grid aspect-4/3 w-full max-w-sm grid-cols-3 gap-2 rounded-[14px] border bg-muted/50 p-3">
            <div class="col-span-2 rounded-[10px] border bg-background"></div>
            <div class="rounded-[10px] border bg-background"></div>
            <div class="rounded-[10px] border bg-background"></div>
            <div class="col-span-2 row-span-2 flex items-center justify-center rounded-[10px] border bg-background">
                <p class="text-sm text-muted-foreground">"Ava is editing"</p>
            </div>
            <div class="rounded-[10px] border bg-background"></div>
            <Cursor>
                <svg viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-5 translate-x-1/2 translate-y-1/2 fill-primary text-primary">
                    <path d=icons::MOUSE_POINTER_2 />
                </svg>
            </Cursor>
            <CursorFollow side_offset=14.0>
                <span class="block rounded-md rounded-ss-none bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground">"Ava"</span>
            </CursorFollow>
        </AnimatedCursor>
    }
}
// </label>

// <align>
fn align() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md grid-cols-2 gap-3">
            {[(CursorAlign::Top, "top"), (CursorAlign::End, "end"), (CursorAlign::Bottom, "bottom"), (CursorAlign::Start, "start")]
                .map(|(align, name)| view! {
                    <AnimatedCursor class="flex aspect-video items-center justify-center rounded-[14px] border bg-card">
                        <code class="font-mono text-xs text-muted-foreground">{name}</code>
                        <Cursor class="size-3" />
                        <CursorFollow align=align side_offset=10.0>
                            <span class="block rounded-md border bg-card px-2 py-0.5 text-xs shadow-sm">"Label"</span>
                        </CursorFollow>
                    </AnimatedCursor>
                })
                .collect_view()}
        </div>
    }
}
// </align>

// <trail>
fn trail() -> impl IntoView {
    view! {
        <AnimatedCursor class="flex w-full max-w-sm flex-col gap-2 overflow-hidden rounded-[14px] border bg-card p-6">
            <p class="relative z-30 text-lg font-semibold">"Slow light"</p>
            <p class="relative z-30 text-sm text-muted-foreground">"A soft glow drifts after the pointer and settles where it stops. A longer duration makes a looser trail."</p>
            <Cursor class="size-2.5 rounded-full bg-primary" />
            <CursorFollow align=CursorAlign::Center class="size-32 rounded-full bg-primary/25 blur-2xl [--cursor-follow-duration:900ms]" />
        </AnimatedCursor>
    }
}
// </trail>
