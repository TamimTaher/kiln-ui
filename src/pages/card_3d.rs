use crate::site::Doc;
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card_3d::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "card-3d",
    group: "Effects",
    title: "3D Card",
    icon: crate::icons::NAV_CARD_3D,
    summary: "A 3D card that tilts toward the pointer while each layer rises to a depth you set, and lies flat under reduced motion.",
    intro: "3D Card turns a card toward the pointer and lifts the layers inside it off its surface, each to a depth you choose, so a title, a photo and a button part like the pages of a pop-up book. It's for the one card on a page that deserves a second look: a featured product, the plan you recommend, a launch announcement. For cards people scan in a grid or read through, a still Card is calmer. To mark one place with a floating label, there's 3D Pin.",
    file: "src/ui/card_3d.rs",
    source: include_str!("../ui/card_3d.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::card_3d::*;

view! {
    <Card3D>
        <Card3DBody class="max-w-sm rounded-[14px] border bg-card p-6">
            <Card3DItem class="text-xl font-semibold" translate_z=50.0>"Make things float in air"</Card3DItem>
            <Card3DItem class="mt-4 w-full" translate_z=100.0>
                <img alt="Mountains above the clouds" class="rounded-[10px]" src="/peaks.jpg" />
            </Card3DItem>
        </Card3DBody>
    </Card3D>
}"#,
    a11y: "Nothing in 3D Card has a role or takes focus. The stage, the card and its layers are plain elements, and the tilt is decoration a screen reader never hears about, so what gets announced is what you put inside: give each image its alt text and keep links and buttons as real elements. When keyboard focus moves to something inside the card, the layers rise as they do on hover, though the card only tilts under a pointer. A button clicked with the mouse doesn't hold them up once the pointer leaves. With reduced motion turned on, the card stays flat and the layers stay put.",
    keys: &[],
    demos: &[
        ("rotate", "Rotate", "A product card for $249 headphones whose layers turn and slide as well as rise. The New badge turns with `rotate_z`, the label shifts sideways with `translate_x`, and the photo tips back with `rotate_x` while `translate_y` lifts it. Each value is the layer's pose while the card is hovered, in degrees or pixels."),
        ("tilt", "Tilt", "Two small cards, Subtle and Strong, with `tilt` set to 5 and 20, and each shows its own angle. That's how far the card turns, in degrees, when the pointer reaches its edge, and it defaults to 10. Keep it low for a large card or a quiet page, and save a high value for a small card meant to feel playful."),
        ("link", "Link", "A travel post card whose title is a link, with the photo at a depth of 40 and the title at 60. The title's layer is the anchor itself, given `href`, so the link carries its own depth with no wrapper around it. Tab to it and the layers rise, though the card stays level."),
    ],
    demo_source: include_str!("card_3d.rs"),
    render,
    api: &[
        ("Card3D", &[("tilt", "f64", "10", "How far the card turns toward the pointer at its edges, in degrees."), ("class", "String", "\"\"", "Extra classes.")]),
        ("Card3DBody", &[("class", "String", "\"\"", "Extra classes: the card's look.")]),
        (
            "Card3DItem",
            &[
                ("translate_z", "f64", "0", "How far it rises toward the viewer while hovered, in pixels."),
                ("translate_x / translate_y", "f64", "0", "How far it moves across and down while hovered, in pixels."),
                ("rotate_x / rotate_y / rotate_z", "f64", "0", "Its turns while hovered, in degrees."),
                ("href", "Option<String>", "None", "Renders the layer as a link."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
    ],
};

demos!(hero, rotate, tilt, link);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Card3D class="w-full p-6">
            <Card3DBody class="w-full max-w-sm rounded-[14px] border bg-card p-6 text-foreground shadow-xl">
                <Card3DItem class="text-xl font-semibold" translate_z=50.0>"Make things float in air"</Card3DItem>
                <Card3DItem class="mt-2 max-w-sm text-sm text-muted-foreground" translate_z=60.0>
                    "Hover over this card: it turns toward the pointer, and each layer rises to its own depth."
                </Card3DItem>
                <Card3DItem class="mt-4 w-full" translate_z=100.0>
                    <img
                        alt="Mountain peaks above a sea of clouds"
                        class="h-44 w-full rounded-[10px] object-cover"
                        height="176"
                        src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&auto=format&fit=crop&q=80"
                        width="352"
                    />
                </Card3DItem>
                <div class="mt-6 flex items-center justify-between">
                    <Card3DItem translate_z=20.0>
                        <Button size=Size::Sm variant=Variant::Ghost>"Try now"</Button>
                    </Card3DItem>
                    <Card3DItem translate_z=20.0>
                        <Button size=Size::Sm>"Sign up"</Button>
                    </Card3DItem>
                </div>
            </Card3DBody>
        </Card3D>
    }
}
// </hero>

// <rotate>
fn rotate() -> impl IntoView {
    view! {
        <Card3D class="w-full p-6">
            <Card3DBody class="relative w-full max-w-xs rounded-[18px] border bg-card p-6 text-foreground shadow-xl">
                <Card3DItem class="absolute -top-3 end-6" rotate_z=-8.0 translate_z=70.0>
                    <Badge>"New"</Badge>
                </Card3DItem>
                <Card3DItem class="text-sm text-muted-foreground" translate_x=-8.0 translate_z=30.0>"Wireless headphones"</Card3DItem>
                <Card3DItem class="mt-1 text-3xl font-semibold" translate_z=50.0>"$249"</Card3DItem>
                <Card3DItem class="mt-6 w-full" rotate_x=12.0 translate_y=-6.0 translate_z=90.0>
                    <img
                        alt="Black headphones on a yellow background"
                        class="aspect-square w-full rounded-[14px] object-cover"
                        height="272"
                        src="https://images.unsplash.com/photo-1505740420928-5e560c06d30e?w=600&auto=format&fit=crop&q=80"
                        width="272"
                    />
                </Card3DItem>
            </Card3DBody>
        </Card3D>
    }
}
// </rotate>

// <tilt>
fn tilt() -> impl IntoView {
    view! {
        <div class="flex w-full flex-wrap items-center justify-center gap-6 p-6">
            {[("Subtle", 5.0), ("Strong", 20.0)]
                .map(|(label, tilt)| view! {
                    <Card3D tilt=tilt>
                        <Card3DBody class="flex size-44 flex-col justify-between rounded-[14px] border bg-card p-4 text-foreground shadow-lg">
                            <Card3DItem class="text-sm font-medium" translate_z=30.0>{label}</Card3DItem>
                            <Card3DItem class="font-mono text-4xl font-semibold tabular-nums" translate_z=60.0>{format!("{tilt}°")}</Card3DItem>
                        </Card3DBody>
                    </Card3D>
                })
                .collect_view()}
        </div>
    }
}
// </tilt>

// <link>
fn link() -> impl IntoView {
    view! {
        <Card3D class="w-full p-6">
            <Card3DBody class="w-full max-w-sm rounded-[14px] border bg-card text-foreground shadow-xl">
                <Card3DItem class="w-full" translate_z=40.0>
                    <img
                        alt="A wooden boat on a turquoise mountain lake"
                        class="aspect-video w-full rounded-t-[14px] object-cover"
                        height="216"
                        src="https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=800&auto=format&fit=crop&q=80"
                        width="384"
                    />
                </Card3DItem>
                <div class="flex flex-col gap-1 p-5">
                    <Card3DItem class="text-xs text-muted-foreground" translate_z=20.0>"Travel · 6 min read"</Card3DItem>
                    <Card3DItem
                        class="inline-flex items-center gap-1 rounded-[6px] text-lg font-semibold outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        href="#lakes"
                        translate_z=60.0
                    >
                        "Ten lakes worth the early alarm"
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4 rtl:-scale-x-100">
                            <path d=crate::icons::ARROW_UP_RIGHT />
                        </svg>
                    </Card3DItem>
                </div>
            </Card3DBody>
        </Card3D>
    }
}
// </link>
