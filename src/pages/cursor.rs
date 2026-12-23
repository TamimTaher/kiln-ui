use crate::site::Doc;
use crate::ui::cursor::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "cursor",
    group: "Media",
    title: "Cursor",
    icon: crate::icons::NAV_CURSOR,
    summary: "A collaborator's cursor: a colored pointer with a name tag and an optional message, placed where that person is.",
    intro: "Cursor draws another person's pointer with a name tag, and a short message when there is one, at a position you give it. It's for multiplayer presence: a shared canvas, a document two people edit, a whiteboard, or a mockup of one. It doesn't follow your own mouse, since the system pointer already does that. When you only need to show who is here, not where they are, use a row of Avatars.",
    file: "src/ui/cursor.rs",
    source: include_str!("../ui/cursor.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::cursor::*;

view! {
    <Cursor color="var(--info)">
        <CursorPointer />
        <CursorBody>
            <CursorName>"Alex"</CursorName>
            <CursorMessage>"editing…"</CursorMessage>
        </CursorBody>
    </Cursor>
}"#,
    a11y: "A Cursor sits over the page without getting in the way: it ignores the pointer, so it never blocks a click on what's under it, and the arrow is hidden from assistive tech. The name and the message are plain text, read wherever the cursor sits in the DOM. When the people present are already listed elsewhere, such as an avatar row, add `attr:aria-hidden=\"true\"` to each Cursor so screen readers don't read them twice. A changing message isn't announced, so use a live region of your own for anything people need to hear.",
    keys: &[],
    demos: &[
        ("colors", "Colours", "Five people in five colors through `color`: your theme's primary when it's left out, then info, success, warning and destructive. The tag's text turns dark on a light color and light on a dark one, with no class to set. Give each collaborator a color from a fixed list, so the same person keeps the same color from one session to the next."),
        ("parts", "Parts", "Three stages of one cursor: a pointer alone, a pointer with Priya's name, and a pointer with her name and a question. When CursorBody holds a CursorMessage, the name dims and the corner by the pointer tightens, so the message reads as what she's saying. Use the bare pointer where name tags would crowd the canvas, such as a zoomed-out board."),
        ("canvas", "Canvas", "Three people on a sketch of a document, each placed with absolute and logical insets such as start-[62%] and top-[34%]. Sam's cursor sits beside a text selection drawn in Sam's color, and Alex, with no color, is typing in primary. In an app, set the position from each person's coordinates as they arrive, and the cursor moves with no code of its own."),
        ("live", "Live positions", "Sam and Priya move over a sketch of a page as their positions arrive, one update every second and a half. Each position is a fraction of the canvas set as `inset-inline-start` and `top` through `style`, so it fits any width and mirrors in right-to-left text. A 700ms transition glides each cursor between updates, and under reduced motion it jumps instead."),
    ],
    demo_source: include_str!("cursor.rs"),
    render,
    api: &[
        ("Cursor", &[("color", "MaybeProp<String>", "var(--primary)", "The person's color, any CSS color."), ("style", "Signal<String>", "\"\"", "Inline style, such as a position that changes."), ("class", "String", "\"\"", "Extra classes, such as a position.")]),
        ("CursorPointer, CursorBody, CursorName, CursorMessage", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, colors, parts, canvas, live);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Cursor>
            <CursorPointer />
            <CursorBody>
                <CursorName>"Alex"</CursorName>
                <CursorMessage>"editing…"</CursorMessage>
            </CursorBody>
        </Cursor>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    let people = [(None, "Alex"), (Some("var(--info)"), "Sam"), (Some("var(--success)"), "Priya"), (Some("var(--warning)"), "Jordan"), (Some("var(--destructive)"), "Mei")];
    view! {
        <div class="flex flex-wrap items-start justify-center gap-x-8 gap-y-6">
            {people
                .map(|(color, name)| view! {
                    <Cursor color=color.map(String::from)>
                        <CursorPointer />
                        <CursorBody>
                            <CursorName>{name}</CursorName>
                        </CursorBody>
                    </Cursor>
                })
                .collect_view()}
        </div>
    }
}
// </colors>

// <parts>
fn parts() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-start justify-center gap-x-12 gap-y-6">
            <Cursor>
                <CursorPointer />
            </Cursor>
            <Cursor>
                <CursorPointer />
                <CursorBody>
                    <CursorName>"Priya"</CursorName>
                </CursorBody>
            </Cursor>
            <Cursor>
                <CursorPointer />
                <CursorBody>
                    <CursorName>"Priya"</CursorName>
                    <CursorMessage>"Can we make this bigger?"</CursorMessage>
                </CursorBody>
            </Cursor>
        </div>
    }
}
// </parts>

// <canvas>
fn canvas() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-md overflow-hidden rounded-[14px] border bg-background p-6 shadow-xs">
            <div class="flex flex-col gap-3">
                <div class="h-3 w-2/5 rounded-full bg-foreground/15"></div>
                <div class="h-2 w-full rounded-full bg-muted"></div>
                <div class="h-2 w-11/12 rounded-full bg-muted"></div>
                <div class="relative h-2 w-3/4 rounded-full bg-muted">
                    <span class="absolute inset-y-[-3px] start-1/4 w-2/5 rounded-[6px] bg-(--info)/20 ring-1 ring-(--info)"></span>
                </div>
                <div class="mt-3 grid grid-cols-3 gap-3">
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                </div>
                <div class="h-2 w-4/5 rounded-full bg-muted"></div>
                <div class="h-2 w-3/5 rounded-full bg-muted"></div>
            </div>
            <Cursor class="absolute start-[62%] top-[34%]" color="var(--info)">
                <CursorPointer />
                <CursorBody>
                    <CursorName>"Sam"</CursorName>
                    <CursorMessage>"Selecting"</CursorMessage>
                </CursorBody>
            </Cursor>
            <Cursor class="absolute start-[18%] top-[62%]" color="var(--success)">
                <CursorPointer />
                <CursorBody>
                    <CursorName>"Priya"</CursorName>
                </CursorBody>
            </Cursor>
            <Cursor class="absolute start-[70%] top-[76%]">
                <CursorPointer />
                <CursorBody>
                    <CursorName>"Alex"</CursorName>
                    <CursorMessage>"typing…"</CursorMessage>
                </CursorBody>
            </Cursor>
        </div>
    }
}
// </canvas>

// <live>
fn live() -> impl IntoView {
    // Each person's pointer as fractions of the canvas, in the order the
    // updates arrive. In an app they come from your realtime service.
    let people = [
        ("var(--info)", "Sam", [(0.58, 0.2), (0.72, 0.42), (0.5, 0.58), (0.66, 0.3)]),
        ("var(--success)", "Priya", [(0.14, 0.58), (0.3, 0.34), (0.2, 0.72), (0.38, 0.5)]),
    ];
    let update = RwSignal::new(0usize);
    let timer = set_interval_with_handle(move || update.update(|u| *u += 1), std::time::Duration::from_millis(1500)).ok();
    on_cleanup(move || {
        if let Some(t) = timer {
            t.clear();
        }
    });
    view! {
        <div class="relative h-56 w-full max-w-md overflow-hidden rounded-[14px] border bg-background p-6 shadow-xs">
            <div aria-hidden="true" class="flex flex-col gap-3">
                <div class="h-3 w-2/5 rounded-full bg-foreground/15"></div>
                <div class="h-2 w-full rounded-full bg-muted"></div>
                <div class="h-2 w-11/12 rounded-full bg-muted"></div>
                <div class="h-2 w-3/4 rounded-full bg-muted"></div>
                <div class="mt-3 grid grid-cols-3 gap-3">
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                    <div class="aspect-4/3 rounded-[10px] bg-muted"></div>
                </div>
            </div>
            {people
                .map(|(color, name, path)| {
                    // Where the pointer is at an update, as insets that mirror in right-to-left text.
                    let place = move || {
                        let (x, y) = path[update.get() % path.len()];
                        format!("inset-inline-start:{}%;top:{}%", x * 100.0, y * 100.0)
                    };
                    view! {
                        <Cursor class="absolute transition-all duration-700 ease-out motion-reduce:transition-none" color=color style=Signal::derive(place)>
                            <CursorPointer />
                            <CursorBody>
                                <CursorName>{name}</CursorName>
                            </CursorBody>
                        </Cursor>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </live>
