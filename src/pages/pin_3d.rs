use crate::site::Doc;
use crate::ui::pin_3d::Pin3D;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pin-3d",
    group: "Effects",
    title: "3D Pin",
    icon: crate::icons::NAV_PIN_3D,
    summary: "A 3D pin card: on hover it leans back while a line of light rises to a label, and with an href the whole card is one link.",
    intro: "3D Pin is a card that leans back under the pointer or keyboard focus, as if a pin had been dropped on it: a line of light rises from its middle to a small label, and rings spread around its base. With an `href`, the whole card is one link named by that label. Use it to point at one thing, such as a featured project or a stand on a floor plan. For a card that turns to follow the pointer, there's 3D Card.",
    file: "src/ui/pin_3d.rs",
    source: include_str!("../ui/pin_3d.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::pin_3d::Pin3D;

view! {
    <Pin3D href="/projects/atlas" title="View project">
        <div class="flex size-72 flex-col gap-1">
            <h3 class="font-semibold">"Atlas"</h3>
            <p class="text-sm text-muted-foreground">"Maps for every team."</p>
        </div>
    </Pin3D>
}"#,
    a11y: "With `href`, a link covers the card and holds nothing but `title` as hidden text, so a screen reader hears one link by that name, then the card's text as plain content. Without a title, the card's whole text names the link. Keyboard focus on the link leans the card back and shows the pin, as hover does. The label, line and rings are hidden from assistive tech, so a card without `href` reads its title from hidden text placed before the card. Under reduced motion nothing moves: the card stays upright, the rings hold still, the line stands at full height, and the layer holding them only fades in.",
    keys: &[("Tab", "Moves focus to the card's link, which leans the card back and shows the pin."), ("Enter", "Follows the link.")],
    demos: &[
        ("image", "Image", "A trail card with a 4:3 photo of a hilltop and a caption giving its name and a 2.4 km loop, linked under the label View trail. Pin3D draws the card's padding, border and rounded corners, so the children are only the photo and the caption under it. The label is also the link's name for screen readers, so make it say where the link goes."),
        ("without_link", "Without a link", "A floor-plan marker for Hall B, stand 42, labeled You are here, with no `href`. The card still leans back and shows its pin under the pointer, but it isn't a link and takes no focus, so the keyboard never brings up the pin. A screen reader still hears You are here before the card's text. Use it where the pin marks a place and nothing opens."),
        ("grid", "Grid", "Two smaller cards side by side, Changelog and Status page, each with its own link and label. Only the hovered one leans back, because each card is its own hover group. Each also keeps 3rem of its own box above the card for the label, so rows of them stack without a label running into the row above."),
    ],
    demo_source: include_str!("pin_3d.rs"),
    render,
    api: &[(
        "Pin3D",
        &[
            ("href", "Option<String>", "None", "Where the card goes; with it, the whole card is one link."),
            ("title", "Option<String>", "None", "The label on the pin, and the link's name."),
            ("rel", "Option<String>", "None", "The link's rel, such as noopener noreferrer."),
            ("target", "Option<String>", "None", "Where the link opens, such as _blank."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, image, without_link, grid);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Pin3D href="#" title="View project">
            <div class="flex size-72 flex-col gap-1 sm:size-80">
                <h3 class="text-base font-semibold">"Design system"</h3>
                <p class="text-sm text-muted-foreground">"Tokens, components and docs for every framework, in one place."</p>
                <div class="mt-3 flex-1 rounded-[10px] bg-linear-to-br from-primary via-primary/50 to-muted"></div>
            </div>
        </Pin3D>
    }
}
// </hero>

// <image>
fn image() -> impl IntoView {
    view! {
        <Pin3D href="#trail" title="View trail">
            <div class="flex w-64 flex-col gap-3 sm:w-72">
                <img
                    alt="A hiker on a rocky hilltop above a misty valley"
                    class="aspect-4/3 w-full rounded-[10px] object-cover"
                    height="216"
                    src="https://images.unsplash.com/photo-1469474968028-56623f02e42e?w=600&auto=format&fit=crop&q=80"
                    width="288"
                />
                <div class="flex items-baseline justify-between gap-2">
                    <h3 class="text-sm font-semibold">"Hilltop at dawn"</h3>
                    <span class="text-xs text-muted-foreground">"2.4 km loop"</span>
                </div>
            </div>
        </Pin3D>
    }
}
// </image>

// <without_link>
fn without_link() -> impl IntoView {
    view! {
        <Pin3D title="You are here">
            <div class="flex size-60 flex-col justify-end gap-1 rounded-[10px] bg-muted p-4">
                <p class="text-sm font-semibold">"Hall B, stand 42"</p>
                <p class="text-xs text-muted-foreground">"Open 9:00 to 18:00"</p>
            </div>
        </Pin3D>
    }
}
// </without_link>

// <grid>
fn grid() -> impl IntoView {
    let projects = [
        ("Changelog", "Release notes, written as you merge.", "#changelog", "Open changelog"),
        ("Status page", "Uptime and incidents, live.", "#status", "Open status"),
    ];
    view! {
        <div class="flex flex-wrap items-center justify-center gap-8 p-4">
            {projects
                .map(|(name, description, href, title)| view! {
                    <Pin3D href=href title=title>
                        <div class="flex size-44 flex-col gap-1">
                            <h3 class="text-sm font-semibold">{name}</h3>
                            <p class="text-xs text-muted-foreground">{description}</p>
                            <div class="mt-2 flex-1 rounded-md bg-linear-to-br from-primary/60 to-muted"></div>
                        </div>
                    </Pin3D>
                })
                .collect_view()}
        </div>
    }
}
// </grid>
