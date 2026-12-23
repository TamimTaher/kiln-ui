use crate::icons::*;
use crate::site::Doc;
use crate::ui::announcement::*;
use crate::ui::badge::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "announcement",
    group: "Feedback",
    title: "Announcement",
    icon: crate::icons::NAV_ANNOUNCEMENT,
    summary: "A one-line pill that puts a release, an outage or a trial deadline above your hero, with a badge naming the kind of news.",
    intro: "An announcement is a rounded pill that holds one line of news, usually with a Badge at its start naming what kind it is, such as a release or a maintenance window. It sits above a landing page's headline or at the top of an app, and it often links to the changelog entry or post with the details. A message about what the reader is doing right now, such as a form that failed to save, belongs in an Alert.",
    file: "src/ui/announcement.rs",
    source: include_str!("../ui/announcement.rs"),
    depends: &["badge"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::announcement::*;
use crate::ui::badge::*;

view! {
    <Announcement>
        <Badge>"Release"</Badge>
        <AnnouncementTitle>"v2.1.0 — Dark mode, faster builds, and 12 new components"</AnnouncementTitle>
    </Announcement>
}"#,
    a11y: "Announcement renders a div with `role=\"status\"`, a polite live region: when its text changes, a screen reader reads the new text after finishing what it was saying. Pass `role=\"alert\"` for news that has to interrupt, such as an outage happening now. Made into a link with `href`, the pill has no role of its own, so the link keeps its role and its text, badge included, becomes its name. On a touch screen, a link announcement grows its hit area to at least 44 pixels tall. Icons are hidden from screen readers.",
    keys: &[],
    demos: &[
        ("variant_default", "Variant default", "The neutral case: a Release badge with the default variant, in the primary color, beside a version line about dark mode, faster builds and new components. Use it for ordinary product news that is neither a problem nor a deadline."),
        ("variant_destructive", "Variant destructive", "A Payment failed badge, destructive with a warning triangle, beside a title saying the last invoice couldn't be processed and asking for new billing details. Keep this color for something that has already gone wrong and needs the reader to act. Keep the title short enough that the fix still shows, because a long one ends in an ellipsis where the pill runs out of room."),
        ("variant_info", "Variant info", "Planned maintenance: an info badge with no icon, and a title giving tonight's two-hour downtime window and saying no action is needed. Info suits news the reader should know about but doesn't have to act on. When it does call for action, pick warning or destructive instead."),
        ("variant_success", "Variant success", "A Deployed badge in success green with a check icon, beside the build time and an arrow, and the whole pill is a link through `href`, so the badge and the title are both part of what the reader clicks. Use it when good news has somewhere to go, such as the deploy's logs."),
        ("variant_warning", "Variant warning", "Trial ending, in a warning amber badge with a triangle icon, beside a line saying the free trial expires in 3 days. Nothing has failed yet, which is what separates it from destructive. Use it for a deadline the reader can still meet, and switch to the error color once the date has passed."),
        ("with_icon", "With icon", "A New features badge in info with a sparkles icon before its label, beside a title about dark mode and 12 new components. The icon is hidden from screen readers, because the label already says what kind of news this is. Add one when it makes the kind of news recognizable at a glance."),
        ("with_link", "With link", "The whole pill is one link, made with `href`, around a Latest update badge and a short title with an arrow. On hover the pill's background tints a little more, and keyboard focus draws a ring around it. Make the whole pill a link when the line teases a changelog entry or a blog post."),
        ("without_badge", "Without badge", "Only a title, saying new features were added and pointing to the logs, with no badge and no arrow, since the pill isn't a link. Without a badge the pill keeps its full start padding. Drop the badge when every line on the page would repeat the same word."),
    ],
    demo_source: include_str!("announcement.rs"),
    render,
    api: &[
        (
            "Announcement",
            &[
                ("href", "Option<String>", "None", "Makes the whole pill a link."),
                ("role", "String", "\"status\"", "`alert` for news that has to interrupt."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("AnnouncementTitle", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, variant_default, variant_destructive, variant_info, variant_success, variant_warning, with_icon, with_link, without_badge);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Announcement>
            <Badge>"Release"</Badge>
            <AnnouncementTitle>"v2.1.0 — Dark mode, faster builds, and 12 new components"</AnnouncementTitle>
        </Announcement>
    }
}
// </hero>

// <variant_default>
fn variant_default() -> impl IntoView {
    view! {
        <Announcement>
            <Badge variant=BadgeVariant::Default>"Release"</Badge>
            <AnnouncementTitle>"v2.1.0 — Dark mode, faster builds, and 12 new components"</AnnouncementTitle>
        </Announcement>
    }
}
// </variant_default>

// <variant_destructive>
fn variant_destructive() -> impl IntoView {
    view! {
        <Announcement>
            <Badge variant=BadgeVariant::Destructive><Icon d=ALERT />" Payment failed"</Badge>
            <AnnouncementTitle>"Your last invoice couldn't be processed. Update your billing info."</AnnouncementTitle>
        </Announcement>
    }
}
// </variant_destructive>

// <variant_info>
fn variant_info() -> impl IntoView {
    view! {
        <Announcement>
            <Badge variant=BadgeVariant::Info>"Maintenance"</Badge>
            <AnnouncementTitle>"Scheduled downtime tonight 2–4 AM UTC. No action needed."</AnnouncementTitle>
        </Announcement>
    }
}
// </variant_info>

// <variant_success>
fn variant_success() -> impl IntoView {
    view! {
        <Announcement href="#">
            <Badge variant=BadgeVariant::Success><Icon d=CIRCLE_CHECK />" Deployed"</Badge>
            <AnnouncementTitle>
                <span class="truncate">"Production build completed in 2m 34s"</span>
                <Icon d=ARROW_UP_RIGHT />
            </AnnouncementTitle>
        </Announcement>
    }
}
// </variant_success>

// <variant_warning>
fn variant_warning() -> impl IntoView {
    view! {
        <Announcement>
            <Badge variant=BadgeVariant::Warning><Icon d=ALERT />" Trial ending"</Badge>
            <AnnouncementTitle>"Your free trial expires in 3 days. Upgrade to keep access."</AnnouncementTitle>
        </Announcement>
    }
}
// </variant_warning>

// <with_icon>
fn with_icon() -> impl IntoView {
    view! {
        <Announcement>
            <Badge variant=BadgeVariant::Info><Icon d=SPARKLES />"New features"</Badge>
            <AnnouncementTitle>"Dark mode and 12 new components available"</AnnouncementTitle>
        </Announcement>
    }
}
// </with_icon>

// <with_link>
fn with_link() -> impl IntoView {
    view! {
        <Announcement href="/">
            <Badge>"Latest update"</Badge>
            <AnnouncementTitle>
                <span class="truncate">"New feature added"</span>
                <Icon d=ARROW_UP_RIGHT />
            </AnnouncementTitle>
        </Announcement>
    }
}
// </with_link>

// <without_badge>
fn without_badge() -> impl IntoView {
    view! {
        <Announcement>
            <AnnouncementTitle>"New features added, check the logs for more details."</AnnouncementTitle>
        </Announcement>
    }
}
// </without_badge>
