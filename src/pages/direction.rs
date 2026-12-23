use crate::examples::rtl_locale::RtlLanguage;
use crate::pages::card;
use crate::site::Doc;
use crate::ui::direction::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "direction",
    group: "Layout",
    title: "Direction",
    icon: crate::icons::NAV_DIRECTION,
    summary: "Tell the code inside which way text reads, for a whole app or one region, so your own layout logic can flip with it.",
    intro: "Direction tells the code inside it which way the text reads, left to right or right to left, for a whole app or for one region of a page. Wrap an Arabic, Hebrew or Persian interface in it, and anything that has to know, such as your own keyboard handling, asks `use_direction`. It renders no element, so the `dir` attribute that flips your CSS, and that the components here read for their arrow keys and submenus, is still yours to set. For one field where people may type in either script, `dir=\"auto\"` on an Input is enough.",
    file: "src/ui/direction.rs",
    source: include_str!("../ui/direction.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::direction::*;

view! {
    <DirectionProvider direction=Direction::Rtl>
        <div dir="rtl">/* your app */</div>
    </DirectionProvider>
}"#,
    a11y: "",
    keys: &[],
    demos: &[
        ("rtl", "RTL", "The Card gallery’s sign-in form inside DirectionProvider. The sign-up and password-reset actions sit at the inline end, and the email field reads left to right."),
        ("nested", "Nested direction", "A left-to-right reference number inside an Arabic or Hebrew region. Each row shows the direction returned by `use_direction`."),
    ],
    demo_source: include_str!("direction.rs"),
    render,
    api: &[
        ("DirectionProvider", &[("direction", "Direction", "—", "`Ltr` or `Rtl`.")]),
        ("use_direction()", &[("returns", "Direction", "Ltr", "The nearest provider's direction.")]),
    ],
};

demos!(hero, rtl, nested);

// <hero>
fn preview() -> impl IntoView {
    let direction = use_direction();
    view! {
        <div class="flex w-full min-w-0 max-w-full items-center gap-2 text-sm">
            <span class="rounded-lg border px-2 py-1">"Start"</span>
            <span class="ms-2 text-muted-foreground">{direction.as_str()}</span>
            <span class="ms-auto rounded-lg border px-2 py-1">"End"</span>
        </div>
    }
}

fn hero() -> impl IntoView {
    view! {
        <DirectionProvider direction=Direction::Ltr>
            <div class="w-full min-w-0 max-w-sm" dir="ltr">{preview()}</div>
        </DirectionProvider>
    }
}
// </hero>

// <rtl>
fn rtl() -> impl IntoView {
    view! {
        <DirectionProvider direction=Direction::Rtl>
            {card::rtl()}
        </DirectionProvider>
    }
}
// </rtl>

// <nested>
fn direction_row(label: &'static str) -> impl IntoView {
    let direction = use_direction();
    view! {
        <div class="flex flex-wrap items-center gap-2 rounded-lg border px-3 py-2 text-sm">
            <span>{label}</span>
            <code class="ms-auto text-muted-foreground"><bdi dir="ltr">{direction.as_str()}</bdi></code>
        </div>
    }
}

fn nested() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <DirectionProvider direction=Direction::Rtl>
            <div class="grid w-full min-w-0 max-w-sm gap-2" dir="rtl" lang=lang.code()>
                {direction_row(lang.text("مرجع الطلب", "מספר אסמכתה"))}
                <DirectionProvider direction=Direction::Ltr>
                    <div dir="ltr" lang="en">
                        {direction_row("ORD-1042")}
                    </div>
                </DirectionProvider>
                {direction_row(lang.text("تم تأكيد الطلب", "ההזמנה אושרה"))}
            </div>
        </DirectionProvider>
    }
}
// </nested>
