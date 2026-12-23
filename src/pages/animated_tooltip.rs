use crate::site::Doc;
use crate::ui::animated_tooltip::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "animated-tooltip",
    group: "Effects",
    title: "Animated Tooltip",
    icon: crate::icons::NAV_ANIMATED_TOOLTIP,
    summary: "A row of overlapping avatars whose name tooltip swings toward the pointer, on a team page, a contributor list or a reviewer row.",
    intro: "Animated Tooltip is a row of overlapping avatars. Point at one, or tab to it, and the person's name and role pop up above the photo, swinging toward the pointer as it moves across. Use it for a team section, a project's contributors or the reviewers on a pull request, where faces come first and names on demand. To label a single icon button, use a Tooltip. For a card with a bio and links about one person, use a Hover Card.",
    file: "src/ui/animated_tooltip.rs",
    source: include_str!("../ui/animated_tooltip.rs"),
    depends: &["avatar"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::animated_tooltip::*;

let team = vec![
    AnimatedTooltipItem { id: "1".into(), name: "John Doe".into(), designation: "Software Engineer".into(), image: Some("https://github.com/shadcn.png".into()), ..Default::default() },
    AnimatedTooltipItem { id: "2".into(), name: "Jane Smith".into(), designation: "Product Manager".into(), ..Default::default() },
];
view! { <AnimatedTooltip items=team /> }"#,
    a11y: "The row is a list, and each avatar is a button, or a link when the person has an `href`. Its name comes from the person's name through `aria-labelledby` and its description from their designation through `aria-describedby`, so a screen reader reads both whether or not the tooltip shows. The photo has an empty alt, since the avatar is already named. Without an `href`, the button is there so keyboard users can reach the name. Escape hides the tooltip of the focused avatar, and of the avatar under the pointer wherever focus is.",
    keys: &[
        ("Tab", "Moves focus to the next avatar and shows its tooltip."),
        ("Shift+Tab", "Moves focus to the previous avatar and shows its tooltip."),
        ("Enter", "Follows the link of an avatar with an href, or presses the button of one without."),
        ("Space", "Presses the button of an avatar without an href."),
        ("Esc", "Hides the tooltip of the focused avatar, or of the avatar under the pointer, until focus or the pointer moves on."),
    ],
    demos: &[
        ("links", "Links", "Four maintainers, each with an `href`, so every avatar is a link to a GitHub profile instead of a button, and a line under the row says so. The tooltip still names the person and gives a line about them. Use links when the row leads somewhere, such as a profile, an author page or a commit history."),
        ("initials", "Initials", "Three reviewers on a pull request, beside a Reviewers label, with their review status as the role. Only the first has a photo, so the other two show the first letters of their name. Keep a label next to the row, as here, so it reads as a list of people before anyone hovers."),
        ("swing", "Swing", "The same three crew members twice, labeled Calm and Lively. The calm row sets --animated-tooltip-sway to 4px and --animated-tooltip-tilt to 4deg, and the lively one sets both to 24, against defaults of 14px and 12deg. Set them with a class on AnimatedTooltip, and keep the swing small where people read the names often."),
    ],
    demo_source: include_str!("animated_tooltip.rs"),
    render,
    api: &[
        ("AnimatedTooltip", &[("items", "Vec<AnimatedTooltipItem>", "—", "The people in the row, in order."), ("class", "String", "\"\"", "Extra classes, such as the swing's variables.")]),
        (
            "AnimatedTooltipItem",
            &[
                ("id", "String", "—", "A unique key for the person."),
                ("name", "String", "—", "The tooltip's first line and the avatar's name."),
                ("designation", "String", "—", "The tooltip's second line."),
                ("image", "Option<String>", "None", "Their photo; initials show without one."),
                ("href", "Option<String>", "None", "Makes the avatar a link."),
            ],
        ),
    ],
};

demos!(hero, links, initials, swing);

/// A person, with an Unsplash portrait when `photo` is given.
fn person(id: &str, name: &str, designation: &str, photo: Option<&str>) -> AnimatedTooltipItem {
    AnimatedTooltipItem {
        id: id.into(),
        name: name.into(),
        designation: designation.into(),
        image: photo.map(|p| format!("https://images.unsplash.com/photo-{p}?w=128&h=128&fit=crop&crop=faces")),
        href: None,
    }
}

// <hero>
fn hero() -> impl IntoView {
    let team = vec![
        person("1", "John Doe", "Software Engineer", Some("1507003211169-0a1dd7228f2d")),
        person("2", "Jane Smith", "Product Manager", Some("1544005313-94ddf0286df2")),
        person("3", "Bob Wilson", "Designer", Some("1500648767791-00dcc994a43e")),
        person("4", "Alice Brown", "Data Scientist", Some("1534528741775-53994a69daeb")),
    ];
    view! {
        <div class="flex items-center justify-center pb-6 pt-20">
            <AnimatedTooltip items=team />
        </div>
    }
}
// </hero>

// <links>
fn links() -> impl IntoView {
    let maintainer = |id: &str, name: &str, designation: &str| AnimatedTooltipItem {
        id: id.into(),
        name: name.into(),
        designation: designation.into(),
        image: Some(format!("https://github.com/{id}.png")),
        href: Some(format!("https://github.com/{id}")),
    };
    let maintainers = vec![
        maintainer("shadcn", "shadcn", "Creator of shadcn/ui"),
        maintainer("evilrabbit", "Evil Rabbit", "Design engineer"),
        maintainer("haydenbleasel", "Hayden Bleasel", "Kibo UI"),
        maintainer("maxleiter", "Max Leiter", "Software engineer"),
    ];
    view! {
        <div class="flex flex-col items-center gap-3 pb-6 pt-20">
            <AnimatedTooltip items=maintainers />
            <p class="text-sm text-muted-foreground">"Each avatar opens a GitHub profile."</p>
        </div>
    }
}
// </links>

// <initials>
fn initials() -> impl IntoView {
    let reviewers = vec![
        person("mara", "Mara Quinn", "Requested changes", Some("1580489944761-15a19d654956")),
        person("theo", "Theo Park", "Approved", None),
        person("ines", "Ines Duarte", "Pending review", None),
    ];
    view! {
        <div class="flex items-center justify-center gap-3 pb-6 pt-20">
            <span class="text-sm text-muted-foreground">"Reviewers"</span>
            <AnimatedTooltip items=reviewers />
        </div>
    }
}
// </initials>

// <swing>
fn swing() -> impl IntoView {
    let crew = || {
        vec![
            person("1", "Sam Rivers", "Captain", Some("1472099645785-5658abf4ff4e")),
            person("2", "Lena Ortiz", "Navigator", Some("1494790108377-be9c29b29330")),
            person("3", "Priya Shah", "Engineer", Some("1438761681033-6461ffad8d80")),
        ]
    };
    view! {
        <div class="flex flex-col items-center gap-10 pb-6 pt-20 sm:flex-row sm:gap-16">
            <div class="flex flex-col items-center gap-3">
                <AnimatedTooltip class="[--animated-tooltip-sway:4px] [--animated-tooltip-tilt:4deg]" items=crew() />
                <span class="text-xs text-muted-foreground">"Calm"</span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <AnimatedTooltip class="[--animated-tooltip-sway:24px] [--animated-tooltip-tilt:24deg]" items=crew() />
                <span class="text-xs text-muted-foreground">"Lively"</span>
            </div>
        </div>
    }
}
// </swing>
