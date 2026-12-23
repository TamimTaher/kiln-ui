use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent};
use crate::ui::marquee::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "marquee",
    group: "Media",
    title: "Marquee",
    icon: crate::icons::NAV_MARQUEE,
    summary: "Logos or cards that loop on their own, hold still under the pointer and stay put for reduced motion.",
    intro: "Marquee loops a row of logos, cards or short quotes across its frame, repeating the items so the line never runs out, and holds still while someone points at it. The loop is a CSS animation the component times from the row's own length, with no marquee library. Reach for it on a marketing page, where the motion is decoration and the items can repeat. When people need to stop on one item and step to the next, use a Carousel. For a tilted wall of images behind a hero, there is the 3D Marquee.",
    file: "src/ui/marquee.rs",
    source: include_str!("../ui/marquee.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::marquee::*;

let logos = [("Acme", "/logos/acme.svg"), ("Globex", "/logos/globex.svg"), ("Initech", "/logos/initech.svg")];
view! {
    <Marquee label="Customer logos">
        <MarqueeContent>
            {logos.map(|(name, src)| view! {
                <MarqueeItem><img alt=name class="h-8 w-auto" src=src /></MarqueeItem>
            }).collect_view()}
        </MarqueeContent>
    </Marquee>
}"#,
    a11y: "The root is a region described as a marquee, with live announcements off, so a screen reader reads the items once instead of following the motion. The copies that close the loop are hidden from screen readers and inert, so each item is read and tabbed to once. The region is named Marquee content until you give it a `label` that says what scrolls, such as Customer logos. Under reduced motion nothing moves: the copies go, and a row wider than the frame scrolls instead. Hover and focus pause the loop, but a strip with nothing to focus can't be stopped by keyboard, so give one beside text a button that sets `paused`, like the Pause button demo's.",
    keys: &[],
    demos: &[
        ("autofill", "Autofill", "Eight logo cards at a `speed` of 100, with `auto_fill` adding copies of the set whenever the frame is wider than one set, so no gap opens before the logos come around again. Use it whenever one set of items can be narrower than the marquee."),
        ("custom_speed", "Custom speed", "The same logo row at a `speed` of 10 pixels a second, a fifth of the default 50. A slow strip suits names or short quotes that someone reads as they pass, and a logo wall can run faster. Set the speed on Marquee, and the time each loop takes follows from the width of the row."),
        ("fade", "Fade", "Two rows of logos. The first sets `show_edges` to false and clips the cards hard at the frame, and the second keeps the default fade and runs the other way with `reverse`. The fade is a mask on the marquee, so it dissolves into whatever sits behind it: a card, a tinted band or a photo."),
        ("orientation_horizontal", "Orientation horizontal", "The logo row with `orientation` set to Horizontal, which is also what you get with no prop: the cards travel from right to left, and the marquee is as tall as they are. Write the prop out when a vertical marquee shares the page, or when the orientation comes from a variable."),
        ("orientation_vertical", "Orientation vertical", "With `orientation` set to Vertical, the cards stack in a column 7rem wide and capped at 20rem tall, and travel downward. The cap matters, because a column taller than one set of cards shows a gap at the top as it moves. Use it in a sidebar or beside a hero, and add `reverse` to send the cards up."),
        ("pause_on_hover", "Pause on hover", "The logo row with `pause_on_interaction` written out, though it is already on by default. The loop holds while the pointer is over it or focus is inside, and starts again once both leave. Keep it on when a logo links somewhere or a name has to be read, and turn it off for a strip with nothing to click."),
        ("pause_button", "Pause button", "The logo row with a Pause button under it that sets `paused`, and the label turns to Play. The button is the only thing that sets the state, so a pause someone chooses holds while the pointer passes over the row, and hover and focus still stop it while it plays. Each logo has a hidden name for screen readers, and under reduced motion the button hides, since nothing moves."),
        ("reverse", "Reverse", "`reverse` runs the logos the other way, from left to right, at the same speed and in the same order. Stack a reversed row under a forward one, as the Fade demo does, and the two read as separate bands passing each other rather than one belt."),
        ("spacing", "Spacing", "`spacing` sets the gap between cards, and between the copies that close the loop, as a CSS length. This row uses 40px against the default of 16px, and hovering it holds the loop so you can look at the gap. Use the prop rather than a gap class on MarqueeContent, which would leave the seam between copies narrower than the rest."),
    ],
    demo_source: include_str!("marquee.rs"),
    render,
    api: &[
        (
            "Marquee",
            &[
                ("orientation", "MarqueeOrientation", "Horizontal", "Horizontal runs toward the start edge; Vertical runs down."),
                ("speed", "f64", "50", "Pixels a second."),
                ("spacing", "String", "\"16px\"", "The gap between items and between the copies, as a CSS length."),
                ("reverse", "bool", "false", "Runs the other way."),
                ("auto_fill", "bool", "false", "Adds copies so a wide frame never shows a gap."),
                ("show_edges", "bool", "true", "Whether the ends fade out."),
                ("pause_on_interaction", "bool", "true", "Whether hover and focus hold the loop."),
                ("paused", "Signal<bool>", "false", "Holds the loop, from your own control."),
                ("label", "String", "\"Marquee content\"", "The region's name: what scrolls."),
            ],
        ),
        ("MarqueeContent", &[("class", "String", "\"\"", "Extra classes for each set.")]),
        ("MarqueeItem", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, autofill, custom_speed, fade, orientation_horizontal, orientation_vertical, pause_on_hover, pause_button, reverse, spacing);

/// The tools in the row: a name and a mark, drawn in the text color.
const LOGOS: [(&str, &str, &str); 8] = [
    ("Google", "0 0 488 512", "M488 261.8C488 403.3 391.1 504 248 504 110.8 504 0 393.2 0 256S110.8 8 248 8c66.8 0 123 24.5 166.3 64.9l-67.5 64.9C258.5 52.6 94.3 116.6 94.3 256c0 86.5 69.1 156.6 153.7 156.6 98.2 0 135-70.4 140.8-106.9H248v-85.3h236.1c2.3 12.7 3.9 24.9 3.9 41.4z"),
    ("Apple", "0 0 24 24", "M17.05 20.28c-.98.95-2.05.8-3.08.35-1.09-.46-2.09-.48-3.24 0-1.44.62-2.2.44-3.06-.35C2.79 15.25 3.51 7.59 9.05 7.31c1.35.07 2.29.74 3.08.8 1.18-.24 2.31-.93 3.57-.84 1.51.12 2.65.72 3.4 1.8-3.12 1.87-2.38 5.98.48 7.13-.57 1.5-1.31 2.99-2.54 4.09zM12.03 7.25c-.15-2.23 1.66-4.07 3.74-4.25.29 2.58-2.34 4.5-3.74 4.25z"),
    ("Next.js", "0 0 24 24", "M11.5725 0c-.1763 0-.3098.0013-.3584.0067-.0516.0053-.2159.021-.3636.0328-3.4088.3073-6.6017 2.1463-8.624 4.9728C1.1004 6.584.3802 8.3666.1082 10.255c-.0962.659-.108.8537-.108 1.7474s.012 1.0884.108 1.7476c.652 4.506 3.8591 8.2919 8.2087 9.6945.7789.2511 1.6.4223 2.5337.5255.3636.04 1.9354.04 2.299 0 1.6117-.1783 2.9772-.577 4.3237-1.2643.2065-.1056.2464-.1337.2183-.1573-.0188-.0139-.8987-1.1938-1.9543-2.62l-1.919-2.592-2.4047-3.5583c-1.3231-1.9564-2.4117-3.556-2.4211-3.556-.0094-.0026-.0187 1.5787-.0235 3.509-.0067 3.3802-.0093 3.5162-.0516 3.596-.061.115-.108.1618-.2064.2134-.075.0374-.1408.0445-.495.0445h-.406l-.1078-.068a.4383.4383 0 01-.1572-.1712l-.0493-.1056.0053-4.703.0067-4.7054.0726-.0915c.0376-.0493.1174-.1125.1736-.143.0962-.047.1338-.0517.5396-.0517.4787 0 .5584.0187.6827.1547.0353.0377 1.3373 1.9987 2.895 4.3608a10760.433 10760.433 0 004.7344 7.1706l1.9002 2.8782.096-.0633c.8518-.5536 1.7525-1.3418 2.4657-2.1627 1.5179-1.7429 2.4963-3.868 2.8247-6.134.0961-.6591.1078-.854.1078-1.7475 0-.8937-.012-1.0884-.1078-1.7476-.6522-4.506-3.8592-8.2919-8.2087-9.6945-.7672-.2487-1.5836-.42-2.4985-.5232-.169-.0176-1.0835-.0366-1.6123-.037zm4.0685 7.217c.3473 0 .4082.0053.4857.047.1127.0562.204.1642.237.2767.0186.061.0234 1.3653.0186 4.3044l-.0067 4.2175-.7436-1.14-.7461-1.14v-3.066c0-1.982.0093-3.0963.0234-3.1502.0375-.1313.1196-.2346.2323-.2955.0961-.0494.1313-.054.4997-.054z"),
    ("ChatGPT", "0 0 24 24", "M22.282 9.821a5.985 5.985 0 0 0-.516-4.91 6.046 6.046 0 0 0-6.51-2.9A6.065 6.065 0 0 0 4.981 4.18a5.985 5.985 0 0 0-3.998 2.9 6.046 6.046 0 0 0 .743 7.097 5.98 5.98 0 0 0 .51 4.911 6.051 6.051 0 0 0 6.515 2.9A5.985 5.985 0 0 0 13.26 24a6.056 6.056 0 0 0 5.772-4.206 5.99 5.99 0 0 0 3.997-2.9 6.056 6.056 0 0 0-.747-7.073zM13.26 22.43a4.476 4.476 0 0 1-2.876-1.04l.141-.081 4.779-2.758a.795.795 0 0 0 .392-.681v-6.737l2.02 1.168a.071.071 0 0 1 .038.052v5.583a4.504 4.504 0 0 1-4.494 4.494zM3.6 18.304a4.47 4.47 0 0 1-.535-3.014l.142.085 4.783 2.759a.771.771 0 0 0 .78 0l5.843-3.369v2.332a.08.08 0 0 1-.033.062L9.74 19.95a4.5 4.5 0 0 1-6.14-1.646zM2.34 7.896a4.485 4.485 0 0 1 2.366-1.973V11.6a.766.766 0 0 0 .388.676l5.815 3.355-2.02 1.168a.076.076 0 0 1-.071 0l-4.83-2.786A4.504 4.504 0 0 1 2.34 7.872zm16.597 3.855-5.833-3.387L15.119 7.2a.076.076 0 0 1 .071 0l4.83 2.791a4.494 4.494 0 0 1-.676 8.105v-5.678a.79.79 0 0 0-.407-.667zm2.01-3.023-.141-.085-4.774-2.782a.776.776 0 0 0-.785 0L9.409 9.23V6.897a.066.066 0 0 1 .028-.061l4.83-2.787a4.5 4.5 0 0 1 6.68 4.66zm-12.64 4.135-2.02-1.164a.08.08 0 0 1-.038-.057V6.075a4.5 4.5 0 0 1 7.375-3.453l-.142.08-4.778 2.758a.795.795 0 0 0-.393.681zm1.097-2.365 2.602-1.5 2.607 1.5v2.999l-2.597 1.5-2.607-1.5Z"),
    ("Claude", "0 0 24 24", "m4.714 15.956 4.718-2.648.079-.23-.08-.128h-.23l-.79-.048-2.695-.073-2.337-.097-2.265-.122-.57-.121-.535-.704.055-.353.48-.321.685.06 1.518.104 2.277.157 1.651.098 2.447.255h.389l.054-.158-.133-.097-.103-.098-2.356-1.596-2.55-1.688-1.336-.972-.722-.491L2 6.223l-.158-1.008.655-.722.88.06.225.061.893.686 1.906 1.476 2.49 1.833.364.304.146-.104.018-.072-.164-.274-1.354-2.446-1.445-2.49-.644-1.032-.17-.619a2.972 2.972 0 0 1-.103-.729L6.287.133 6.7 0l.995.134.42.364.619 1.415L9.735 4.14l1.555 3.03.455.898.243.832.09.255h.159V9.01l.127-1.706.237-2.095.23-2.695.08-.76.376-.91.747-.492.583.28.48.685-.067.444-.286 1.851-.558 2.903-.365 1.942h.213l.243-.242.983-1.306 1.652-2.064.728-.82.85-.904.547-.431h1.032l.759 1.129-.34 1.166-1.063 1.347-.88 1.142-1.263 1.7-.79 1.36.074.11.188-.02 2.853-.606 1.542-.28 1.84-.315.832.388.09.395-.327.807-1.967.486-2.307.462-3.436.813-.043.03.049.061 1.548.146.662.036h1.62l3.018.225.79.522.473.638-.08.485-1.213.62-1.64-.389-3.825-.91-1.31-.329h-.183v.11l1.093 1.068 2.003 1.81 2.508 2.33.127.578-.321.455-.34-.049-2.204-1.657-.85-.747-1.925-1.62h-.127v.17l.443.649 2.343 3.521.122 1.08-.17.353-.607.213-.668-.122-1.372-1.924-1.415-2.168-1.141-1.943-.14.08-.674 7.254-.316.37-.728.28-.607-.461-.322-.747.322-1.476.388-1.924.316-1.53.285-1.9.17-.632-.012-.042-.14.018-1.432 1.967-2.18 2.945-1.724 1.845-.413.164-.716-.37.066-.662.401-.589 2.386-3.036 1.439-1.882.929-1.086-.006-.158h-.055L4.138 18.56l-1.13.146-.485-.456.06-.746.231-.243 1.907-1.312Z"),
    ("Vite", "0 0 24 24", "m8.286 10.578.512-8.657a.306.306 0 0 1 .247-.282L17.377.006a.306.306 0 0 1 .353.385l-1.558 5.403a.306.306 0 0 0 .352.385l2.388-.46a.306.306 0 0 1 .332.438l-6.79 13.55-.123.19a.294.294 0 0 1-.252.14c-.177 0-.35-.152-.305-.369l1.095-5.301a.306.306 0 0 0-.388-.355l-1.433.435a.306.306 0 0 1-.389-.354l.69-3.375a.306.306 0 0 0-.37-.36l-2.32.536a.306.306 0 0 1-.374-.316zm14.976-7.926L17.284 3.74l-.544 1.887 2.077-.4a.8.8 0 0 1 .84.369.8.8 0 0 1 .034.783L12.9 19.93l-.013.025-.015.023-.122.19a.801.801 0 0 1-.672.37.826.826 0 0 1-.634-.302.8.8 0 0 1-.16-.67l1.029-4.981-1.12.34a.81.81 0 0 1-.86-.262.802.802 0 0 1-.165-.67l.63-3.08-2.027.468a.808.808 0 0 1-.768-.233.81.81 0 0 1-.217-.6l.389-6.57-7.44-1.33a.612.612 0 0 0-.64.906L11.58 23.691a.612.612 0 0 0 1.066-.004l11.26-20.135a.612.612 0 0 0-.644-.9z"),
    ("Vue", "0 0 24 24", "M24,1.61H14.06L12,5.16,9.94,1.61H0L12,22.39ZM12,14.08,5.16,2.23H9.59L12,6.41l2.41-4.18h4.43Z"),
    ("React", "0 0 24 24", "M14.23 12.004a2.236 2.236 0 0 1-2.235 2.236 2.236 2.236 0 0 1-2.236-2.236 2.236 2.236 0 0 1 2.235-2.236 2.236 2.236 0 0 1 2.236 2.236zm2.648-10.69c-1.346 0-3.107.96-4.888 2.622-1.78-1.653-3.542-2.602-4.887-2.602-.41 0-.783.093-1.106.278-1.375.793-1.683 3.264-.973 6.365C1.98 8.917 0 10.42 0 12.004c0 1.59 1.99 3.097 5.043 4.03-.704 3.113-.39 5.588.988 6.38.32.187.69.275 1.102.275 1.345 0 3.107-.96 4.888-2.624 1.78 1.654 3.542 2.603 4.887 2.603.41 0 .783-.09 1.106-.275 1.374-.792 1.683-3.263.973-6.365C22.02 15.096 24 13.59 24 12.004c0-1.59-1.99-3.097-5.043-4.032.704-3.11.39-5.587-.988-6.38-.318-.184-.688-.277-1.092-.278zm-.005 1.09v.006c.225 0 .406.044.558.127.666.382.955 1.835.73 3.704-.054.46-.142.945-.25 1.44-.96-.236-2.006-.417-3.107-.534-.66-.905-1.345-1.727-2.035-2.447 1.592-1.48 3.087-2.292 4.105-2.295zm-9.77.02c1.012 0 2.514.808 4.11 2.28-.686.72-1.37 1.537-2.02 2.442-1.107.117-2.154.298-3.113.538-.112-.49-.195-.964-.254-1.42-.23-1.868.054-3.32.714-3.707.19-.09.4-.127.563-.132zm4.882 3.05c.455.468.91.992 1.36 1.564-.44-.02-.89-.034-1.345-.034-.46 0-.915.01-1.36.034.44-.572.895-1.096 1.345-1.565zM12 8.1c.74 0 1.477.034 2.202.093.406.582.802 1.203 1.183 1.86.372.64.71 1.29 1.018 1.946-.308.655-.646 1.31-1.013 1.95-.38.66-.773 1.288-1.18 1.87-.728.063-1.466.098-2.21.098-.74 0-1.477-.035-2.202-.093-.406-.582-.802-1.204-1.183-1.86-.372-.64-.71-1.29-1.018-1.946.303-.657.646-1.313 1.013-1.954.38-.66.773-1.286 1.18-1.868.728-.064 1.466-.098 2.21-.098zm-3.635.254c-.24.377-.48.763-.704 1.16-.225.39-.435.782-.635 1.174-.265-.656-.49-1.31-.676-1.947.64-.15 1.315-.283 2.015-.386zm7.26 0c.695.103 1.365.23 2.006.387-.18.632-.405 1.282-.66 1.933-.2-.39-.41-.783-.64-1.174-.225-.392-.465-.774-.705-1.146zm3.063.675c.484.15.944.317 1.375.498 1.732.74 2.852 1.708 2.852 2.476-.005.768-1.125 1.74-2.857 2.475-.42.18-.88.342-1.355.493-.28-.958-.646-1.956-1.1-2.98.45-1.017.81-2.01 1.085-2.964zm-13.395.004c.278.96.645 1.957 1.1 2.98-.45 1.017-.812 2.01-1.086 2.964-.484-.15-.944-.318-1.37-.5-1.732-.737-2.852-1.706-2.852-2.474 0-.768 1.12-1.742 2.852-2.476.42-.18.88-.342 1.356-.494zm11.678 4.28c.265.657.49 1.312.676 1.948-.64.157-1.316.29-2.016.39.24-.375.48-.762.705-1.158.225-.39.435-.788.636-1.18zm-9.945.02c.2.392.41.783.64 1.175.23.39.465.772.705 1.143-.695-.102-1.365-.23-2.006-.386.18-.63.406-1.282.66-1.933zM17.92 16.32c.112.493.2.968.254 1.423.23 1.868-.054 3.32-.714 3.708-.147.09-.338.128-.563.128-1.012 0-2.514-.807-4.11-2.28.686-.72 1.37-1.536 2.02-2.44 1.107-.118 2.154-.3 3.113-.54zm-11.83.01c.96.234 2.006.415 3.107.532.66.905 1.345 1.727 2.035 2.446-1.595 1.483-3.092 2.295-4.11 2.295-.22-.005-.406-.05-.553-.132-.666-.38-.955-1.834-.73-3.703.054-.46.142-.944.25-1.438zm4.56.64c.44.02.89.034 1.345.034.46 0 .915-.01 1.36-.034-.44.572-.895 1.095-1.345 1.565-.455-.47-.91-.993-1.36-1.565z"),
];

/// One card per logo, with the name hidden for screen readers when `named`.
fn logos(named: bool, center: bool) -> impl IntoView {
    LOGOS
        .map(|(name, view_box, d)| view! {
            <MarqueeItem>
                <Card>
                    <CardContent class=if center { "flex justify-center" } else { "" }>
                        <svg aria-hidden="true" class="size-10" fill="currentColor" viewBox=view_box><path d=d /></svg>
                        {named.then(|| view! { <span class="sr-only">{name}</span> })}
                    </CardContent>
                </Card>
            </MarqueeItem>
        })
        .collect_view()
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Marquee>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </hero>

// <autofill>
fn autofill() -> impl IntoView {
    view! {
        <Marquee auto_fill=true speed=100.0>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </autofill>

// <custom_speed>
fn custom_speed() -> impl IntoView {
    view! {
        <Marquee speed=10.0>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </custom_speed>

// <fade>
fn fade() -> impl IntoView {
    view! {
        <div class="flex w-full flex-col gap-6 overflow-hidden">
            <Marquee show_edges=false>
                <MarqueeContent>{logos(false, false)}</MarqueeContent>
            </Marquee>
            <Marquee reverse=true>
                <MarqueeContent>{logos(false, false)}</MarqueeContent>
            </Marquee>
        </div>
    }
}
// </fade>

// <orientation_horizontal>
fn orientation_horizontal() -> impl IntoView {
    view! {
        <Marquee orientation=MarqueeOrientation::Horizontal>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </orientation_horizontal>

// <orientation_vertical>
fn orientation_vertical() -> impl IntoView {
    view! {
        <Marquee class="max-h-80 w-full max-w-28" orientation=MarqueeOrientation::Vertical>
            <MarqueeContent>{logos(false, true)}</MarqueeContent>
        </Marquee>
    }
}
// </orientation_vertical>

// <pause_on_hover>
fn pause_on_hover() -> impl IntoView {
    view! {
        <Marquee pause_on_interaction=true>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </pause_on_hover>

// <pause_button>
fn pause_button() -> impl IntoView {
    // Only the button sets this. Hover and focus still hold the row while it
    // plays, and a pause chosen here outlasts the pointer passing over it.
    let paused = RwSignal::new(false);
    view! {
        <div class="flex w-full flex-col items-center gap-4">
            <Marquee label="Tools we build with" paused=paused>
                <MarqueeContent>{logos(true, false)}</MarqueeContent>
            </Marquee>
            <Button class="motion-reduce:hidden" on:click=move |_| paused.update(|p| *p = !*p) size=Size::Sm variant=Variant::Outline>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d=move || if paused.get() { crate::icons::PLAY } else { crate::icons::PAUSE } />
                </svg>
                {move || if paused.get() { "Play" } else { "Pause" }}
            </Button>
        </div>
    }
}
// </pause_button>

// <reverse>
fn reverse() -> impl IntoView {
    view! {
        <Marquee reverse=true>
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </reverse>

// <spacing>
fn spacing() -> impl IntoView {
    view! {
        <Marquee spacing="40px">
            <MarqueeContent>{logos(false, false)}</MarqueeContent>
        </Marquee>
    }
}
// </spacing>
