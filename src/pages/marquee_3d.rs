use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::marquee_3d::Marquee3D;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "marquee-3d",
    group: "Effects",
    title: "3D Marquee",
    icon: crate::icons::NAV_MARQUEE_3D,
    summary: "A 3D marquee: images laid back at an angle in columns that scroll in opposite directions, and hold still for reduced motion.",
    intro: "3D Marquee lays a grid of images back at an angle and keeps its columns scrolling without end, every other one the other way. It's a backdrop that says there's a lot here, behind a hero heading or at the top of a template gallery, with what the section says set over it in real text. For a row of logos or quotes that people should read, use a Marquee instead.",
    file: "src/ui/marquee_3d.rs",
    source: include_str!("../ui/marquee_3d.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::marquee_3d::Marquee3D;

let screenshots = (1..=8).map(|n| format!("/shots/{n}.jpg")).collect::<Vec<_>>();
view! { <Marquee3D class="h-96" images=screenshots /> }"#,
    a11y: "Everything in the grid is decoration. Each image has an empty alt, the tiles repeated to close the loop are hidden from assistive tech, and nothing in it takes focus, so a screen reader passes over it. Put what the section says in real text over it or beside it. Under reduced motion the columns hold still and the tiles don't lift. Otherwise the columns never stop on their own, and hovering pauses them only with `pause_on_hover` and a mouse, so a backdrop that stays on screen needs a pause button that sets `paused`, like the one in the Hero demo.",
    keys: &[],
    demos: &[
        ("colors", "Colors", "Sixteen tiles painted with `colors` instead of images, using theme tokens such as var(--chart-1), var(--primary) and var(--muted), so the grid changes with the theme and in dark mode. Any CSS color works. Reach for it before the screenshots exist, or where photos would compete with the content beside it. When both are given, colors wins over images."),
        ("reverse", "Reverse", "Eight photos in three columns, with `reverse` turning the grid to lean the other way. The tiles are dealt out in order, three, three and two, and each column repeats its own until a set holds at least four. Use it to mirror a second marquee on the same page, or when the default lean runs against the layout around it."),
        ("hero_section", "Hero", "A travel gallery's hero, with the marquee placed absolutely behind a heading, a line of copy and a Start a gallery button, at 60% opacity. A radial wash keeps the words readable, and a `duration` of 40 seconds doesn't pull the eye from the heading. The pause button in the corner sets `paused`, so anyone can stop the backdrop from the keyboard or on a phone."),
        ("pause_on_hover", "Pause on hover", "Eight images at a fast `duration` of 12 seconds, with `pause_on_hover` set, so every column stops while the pointer is over the grid and a tile can be looked at. The tile under the pointer still slides up its column and grows a little. A pause helps most at a speed like this one, and it needs a mouse or trackpad, since touch screens don't hover."),
    ],
    demo_source: include_str!("marquee_3d.rs"),
    render,
    api: &[(
        "Marquee3D",
        &[
            ("images", "Vec<String>", "[]", "The images' URLs, one tile each. 8 to 16 fill the grid well."),
            ("colors", "Option<Vec<String>>", "None", "Tiles painted a color each instead: any CSS color."),
            ("columns", "usize", "4", "How many columns the tiles are dealt into, in order."),
            ("duration", "f64", "20", "Seconds one column takes to scroll by its own length."),
            ("pause_on_hover", "bool", "false", "Whether the columns stop while the pointer is over the grid."),
            ("paused", "Signal<bool>", "false", "Holds the columns still, for a pause button of yours."),
            ("reverse", "bool", "false", "Leans the grid the other way."),
            ("class", "String", "\"\"", "Extra classes, such as a height."),
        ],
    )],
};

demos!(hero, colors, reverse, hero_section, pause_on_hover);

fn photos(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| format!("https://images.unsplash.com/photo-{id}?w=480&auto=format&fit=crop&q=70")).collect()
}

// <hero>
fn hero() -> impl IntoView {
    let images = photos(&[
        "1506744038136-46273834b3fb", "1469474968028-56623f02e42e", "1501785888041-af3ef285b470", "1441974231531-c6227db76b6e",
        "1470071459604-3b5ec3a7fe05", "1486325212027-8081e485255e", "1487958449943-2429e8be8625", "1475924156734-496f6cac6ec1",
        "1507525428034-b723cf961d3e", "1472214103451-9374bd1c798e", "1504567961542-e24d9439a724", "1431576901776-e539bd916ba2",
        "1506905925346-21bda4d32df4", "1449157291145-7efd050a4d0e", "1518770660439-4636190af475", "1488590528505-98d2b5aba04b",
    ]);
    view! { <Marquee3D class="h-96 rounded-[14px]" images=images /> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    let colors = [
        "var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-4)", "var(--chart-5)", "var(--primary)", "var(--muted)", "var(--foreground)",
        "var(--chart-2)", "var(--chart-4)", "var(--chart-1)", "var(--chart-3)", "var(--muted)", "var(--chart-5)", "var(--primary)", "var(--muted-foreground)",
    ]
    .map(String::from)
    .to_vec();
    view! { <Marquee3D class="h-96 rounded-[14px]" colors=colors /> }
}
// </colors>

// <reverse>
fn reverse() -> impl IntoView {
    let images = photos(&[
        "1486325212027-8081e485255e", "1487958449943-2429e8be8625", "1449157291145-7efd050a4d0e", "1497366216548-37526070297c",
        "1497366754035-f200968a6e72", "1497366811353-6870744d04b2", "1497215728101-856f4ea42174", "1431576901776-e539bd916ba2",
    ]);
    view! { <Marquee3D class="h-80 rounded-[14px]" columns=3 images=images reverse=true /> }
}
// </reverse>

// <hero_section>
fn hero_section() -> impl IntoView {
    let images = photos(&[
        "1506744038136-46273834b3fb", "1469474968028-56623f02e42e", "1501785888041-af3ef285b470", "1441974231531-c6227db76b6e",
        "1470071459604-3b5ec3a7fe05", "1475924156734-496f6cac6ec1", "1507525428034-b723cf961d3e", "1472214103451-9374bd1c798e",
        "1504567961542-e24d9439a724", "1506905925346-21bda4d32df4", "1431576901776-e539bd916ba2", "1449157291145-7efd050a4d0e",
    ]);
    // A backdrop that moves on its own for as long as the hero is on screen
    // needs a way to stop it (WCAG 2.2.2), from the keyboard and on touch too.
    let paused = RwSignal::new(false);
    view! {
        <section class="relative isolate h-[28rem] w-full overflow-hidden rounded-[14px]">
            <Marquee3D class="absolute inset-0 -z-10 opacity-60" duration=40.0 images=images paused=paused />
            <div class="flex h-full flex-col items-center justify-center gap-4 bg-radial from-background/95 from-30% to-background/40 px-6 text-center">
                <h2 class="max-w-md text-balance text-3xl font-semibold tracking-tight">"Every trip, in one place"</h2>
                <p class="max-w-sm text-pretty text-muted-foreground">"Photos from the road, sorted by place and date, ready to share."</p>
                <Button>"Start a gallery"</Button>
            </div>
            <span class="absolute bottom-3 end-3 flex motion-reduce:hidden">
                <Button
                    attr:aria-label=move || if paused.get() { "Play the background" } else { "Pause the background" }
                    on:click=move |_| paused.update(|p| *p = !*p)
                    size=Size::IconSm
                    variant=Variant::Outline
                >
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4">
                        <path d=move || if paused.get() { crate::icons::PLAY } else { crate::icons::PAUSE } />
                    </svg>
                </Button>
            </span>
        </section>
    }
}
// </hero_section>

// <pause_on_hover>
fn pause_on_hover() -> impl IntoView {
    let images = photos(&[
        "1618005182384-a83a8bd57fbe", "1557672172-298e090bd0f1", "1550859492-d5da9d8e45f3", "1579546929518-9e396f3cc809",
        "1518770660439-4636190af475", "1488590528505-98d2b5aba04b", "1634986666676-ec8fd927c23d", "1635322966219-b75ed372eb01",
    ]);
    view! { <Marquee3D class="h-80 rounded-[14px]" duration=12.0 images=images pause_on_hover=true /> }
}
// </pause_on_hover>
