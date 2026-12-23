use crate::site::Doc;
use crate::ui::anatomy::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "anatomy",
    group: "Docs",
    title: "Anatomy",
    icon: crate::icons::NAV_ANATOMY,
    summary: "Draw a component's parts as labeled boxes on a 1200 by 630 canvas, in your theme's colors, for docs pages.",
    intro: "Anatomy draws a component as flat boxes on a 1200 by 630 canvas, with a callout naming each part. Reach for it on a docs page when the reader needs the structure more than a picture of the finished thing: which part holds which, and what each is called in code. It paints from your theme, so a dark page gets a dark figure without a second image. For the props each part takes, put a Type Table under the figure.",
    file: "src/ui/anatomy.rs",
    source: include_str!("../ui/anatomy.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::anatomy::*;

// Every number is in canvas units. A nested part's x and y count from its
// parent's top-left corner, so moving the root moves everything inside it.
view! {
    <Anatomy title="Checkbox anatomy">
        <AnatomyPart boxed=true height=120.0 name="root" rx=16.0 width=600.0 x=300.0 y=255.0>
            <AnatomyPart height=56.0 name="control" rx=10.0 side=AnatomySide::Start tone=AnatomyTone::Emphasis width=56.0 x=32.0 y=32.0>
                <AnatomyCheck size=24.0 />
            </AnatomyPart>
            <AnatomyPart height=120.0 name="label" side=AnatomySide::Bottom width=460.0 x=104.0>
                <AnatomyText font_size=40.0>"Checkbox Label"</AnatomyText>
            </AnatomyPart>
        </AnatomyPart>
    </Anatomy>
}"#,
    a11y: "The drawing is one image named by `title`, which falls back to Component anatomy when you leave it out, so give each diagram a name that says what it shows, such as Checkbox anatomy. The part names and the text inside parts are hidden from assistive tech, because read in the order the parts nest they don't tell anyone what holds what. Say that in `description`, which becomes the image's description, as the first preview does, or in the page's prose. It takes no focus and has no keys.",
    keys: &[],
    demos: &[
        ("accordion", "Accordion", "The figure for an Accordion page. A dashed box marks the root, a brace on the start side spans the open item's trigger and content, and the closed item below calls out its chevron with an elbow. Draw one item open and one closed like this when some parts only exist in one state."),
        ("action_bar", "Action bar", "The Action Bar figure: a count chip, then Edit, Export, Archive and an emphasized Delete under one brace labeled body, a separator on an elbow and a close mark. The buttons and two of the three separators have no label, so the bar still looks whole while only five parts are named. Use a brace for a region and an elbow for a part too thin to point at."),
        ("toc", "TOC", "The table of contents figure names the root, the On this page title, the start-side indicator, the current item and a link. The current row and the indicator use the Emphasis tone, and two plain rows with an empty label fill out the list. Pick this layout for a vertical component where the parts stack and each callout needs its own side."),
    ],
    demo_source: include_str!("anatomy.rs"),
    render,
    api: &[
        (
            "Anatomy",
            &[
                ("title", "String", "\"Component anatomy\"", "The figure's accessible name."),
                ("description", "Option<String>", "None", "Its accessible description: which part holds which."),
                ("dir", "AnatomyDir", "Ltr", "Rtl mirrors every part's x and callout."),
                ("colors", "Option<AnatomyColors>", "theme", "AnatomyColors::css() or ::share(), or your own."),
                ("brand", "Option<String>", "None", "A round mark in the corner, then this text unless empty."),
                ("share", "bool", "false", "A bare SVG with fixed colors and fonts, for images."),
                ("class", "String", "\"\"", "Extra classes for the figure."),
            ],
        ),
        (
            "AnatomyPart",
            &[
                ("x / y", "f64", "0", "Its top-left corner in its parent (x mirrored in Rtl)."),
                ("width / height", "Option<f64>", "rest of parent", "Its size."),
                ("name", "Option<String>", "None", "Its name, and its label when `label` is unset."),
                ("label", "Option<String>", "name", "The callout's text; an empty string draws none."),
                ("side", "AnatomySide", "Top", "Top, Bottom, Start or End: where the label sits."),
                ("align", "AnatomyAlign", "Center", "Where along its side the callout leaves the part."),
                ("callout", "AnatomyCallout", "Line", "Line, Brace along its edge, or Elbow."),
                ("tone", "Option<AnatomyTone>", "None", "Surface (a card) or Emphasis; unfilled when unset."),
                ("rx", "Option<AnatomyCorners>", "None", "A radius (16.0) or AnatomyCorners per corner."),
                ("boxed", "bool", "false", "A dashed box around it; its children's callouts start at the box."),
            ],
        ),
        (
            "AnatomyText",
            &[
                ("align", "AnatomyTextAlign", "Start", "Start, Center or End in its part."),
                ("font_size", "f64", "26", "In canvas units."),
                ("font_weight", "u16", "500", "Its weight."),
                ("muted", "bool", "false", "Softer, for secondary copy."),
                ("pad_x", "f64", "24", "The space to the part's edge."),
            ],
        ),
        ("AnatomyChevron", &[("up", "bool", "false", "Points up instead of down."), ("center", "bool", "false", "Centered instead of at the end."), ("size", "f64", "18", "Its width.")]),
        ("AnatomyCheck / AnatomyX", &[("size", "f64", "18 / 16", "Its size, centered in its part.")]),
    ],
};

demos!(hero, accordion, action_bar, toc);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Anatomy description="The root holds the control, a box with a check, and the label text after it." title="Checkbox anatomy">
            <AnatomyPart boxed=true height=120.0 name="root" rx=16.0 width=600.0 x=300.0 y=255.0>
                <AnatomyPart height=56.0 name="control" rx=10.0 side=AnatomySide::Start tone=AnatomyTone::Emphasis width=56.0 x=32.0 y=32.0>
                    <AnatomyCheck size=24.0 />
                </AnatomyPart>
                <AnatomyPart height=120.0 name="label" side=AnatomySide::Bottom width=460.0 x=104.0>
                    <AnatomyText font_size=40.0>"Checkbox Label"</AnatomyText>
                </AnatomyPart>
            </AnatomyPart>
        </Anatomy>
    }
}
// </hero>

// <accordion>
fn accordion() -> impl IntoView {
    const CARD_H: f64 = 248.0;
    const CARD_W: f64 = 560.0;
    const CONTENT_H: f64 = 120.0;
    const INDICATOR: f64 = 52.0;
    const RX: f64 = 14.0;
    const TRIGGER_H: f64 = 64.0;
    view! {
        <Anatomy title="Accordion anatomy">
            <AnatomyPart align=AnatomyAlign::Start boxed=true height=CARD_H name="root" width=CARD_W x=320.0 y=168.0>
                <AnatomyPart callout=AnatomyCallout::Brace height=TRIGGER_H + CONTENT_H name="item" side=AnatomySide::Start width=CARD_W>
                    <AnatomyPart
                        align=AnatomyAlign::End
                        height=TRIGGER_H
                        name="item trigger"
                        rx=AnatomyCorners { tl: RX, tr: RX, ..Default::default() }
                        tone=AnatomyTone::Surface
                        width=CARD_W
                    >
                        <AnatomyText>"Section 1"</AnatomyText>
                        <AnatomyChevron up=true />
                    </AnatomyPart>
                    <AnatomyPart height=CONTENT_H name="item content" side=AnatomySide::End tone=AnatomyTone::Surface width=CARD_W y=TRIGGER_H>
                        <AnatomyText>"Content for section 1"</AnatomyText>
                    </AnatomyPart>
                </AnatomyPart>
                <AnatomyPart
                    height=TRIGGER_H
                    label=""
                    rx=AnatomyCorners { bl: RX, br: RX, ..Default::default() }
                    tone=AnatomyTone::Surface
                    width=CARD_W
                    y=TRIGGER_H + CONTENT_H
                >
                    <AnatomyText>"Section 2"</AnatomyText>
                    <AnatomyPart callout=AnatomyCallout::Elbow height=TRIGGER_H name="item indicator" side=AnatomySide::Bottom width=INDICATOR x=CARD_W - INDICATOR>
                        <AnatomyChevron center=true />
                    </AnatomyPart>
                </AnatomyPart>
            </AnatomyPart>
        </Anatomy>
    }
}
// </accordion>

// <action_bar>
fn action_bar() -> impl IntoView {
    const INNER_H: f64 = 56.0;
    const PAD: f64 = 16.0;
    const SEP_H: f64 = 36.0;
    const CHIP_RX: f64 = 10.0;
    // An unlabeled button in the body: its x, width and word.
    let button = |x: f64, width: f64, word: &'static str| {
        view! {
            <AnatomyPart height=INNER_H label="" width=width x=x>
                <AnatomyText font_size=22.0 pad_x=16.0>{word}</AnatomyText>
            </AnatomyPart>
        }
    };
    view! {
        <Anatomy title="Action Bar anatomy">
            <AnatomyPart align=AnatomyAlign::Start boxed=true height=88.0 name="content" rx=16.0 tone=AnatomyTone::Surface width=671.0 x=264.0 y=271.0>
                <AnatomyPart height=INNER_H name="value" rx=CHIP_RX side=AnatomySide::Start tone=AnatomyTone::Emphasis width=56.0 x=PAD y=PAD>
                    <AnatomyText>"3"</AnatomyText>
                </AnatomyPart>
                <AnatomyPart height=SEP_H label="" tone=AnatomyTone::Surface width=2.0 x=82.0 y=PAD + (INNER_H - SEP_H) / 2.0 />
                <AnatomyPart callout=AnatomyCallout::Brace height=INNER_H name="body" side=AnatomySide::Bottom width=485.0 x=95.0 y=PAD>
                    {button(0.0, 100.0, "Edit")}
                    {button(108.0, 120.0, "Export")}
                    {button(236.0, 120.0, "Archive")}
                    <AnatomyPart height=SEP_H label="" tone=AnatomyTone::Surface width=2.0 x=364.0 y=(INNER_H - SEP_H) / 2.0 />
                    <AnatomyPart height=INNER_H label="" rx=CHIP_RX tone=AnatomyTone::Emphasis width=110.0 x=375.0>
                        <AnatomyText font_size=22.0 pad_x=16.0>"Delete"</AnatomyText>
                    </AnatomyPart>
                </AnatomyPart>
                <AnatomyPart
                    callout=AnatomyCallout::Elbow
                    height=SEP_H
                    name="separator"
                    side=AnatomySide::Bottom
                    tone=AnatomyTone::Surface
                    width=2.0
                    x=590.0
                    y=PAD + (INNER_H - SEP_H) / 2.0
                />
                <AnatomyPart height=INNER_H name="close" rx=CHIP_RX width=52.0 x=603.0 y=PAD>
                    <AnatomyX />
                </AnatomyPart>
            </AnatomyPart>
        </Anatomy>
    }
}
// </action_bar>

// <toc>
fn toc() -> impl IntoView {
    const BAR_GAP: f64 = 16.0;
    const BAR_H: f64 = 36.0;
    const BOX_W: f64 = 400.0;
    const LIST_X: f64 = 58.0;
    const LIST_Y: f64 = 92.0;
    const PAD: f64 = 32.0;
    const RX: f64 = 8.0;
    const BAR_W: f64 = BOX_W - LIST_X - PAD;
    // The nth row of the list.
    let row = |n: f64| LIST_Y + (BAR_H + BAR_GAP) * n;
    view! {
        <Anatomy title="Table of Contents anatomy">
            <AnatomyPart align=AnatomyAlign::Start boxed=true height=360.0 name="root" width=BOX_W x=400.0 y=135.0>
                <AnatomyPart align=AnatomyAlign::End height=40.0 name="title" width=BOX_W - PAD * 2.0 x=PAD y=24.0>
                    <AnatomyText font_size=22.0 font_weight=600 pad_x=0.0>"On this page"</AnatomyText>
                </AnatomyPart>
                <AnatomyPart height=36.0 name="indicator" rx=2.0 side=AnatomySide::Start tone=AnatomyTone::Emphasis width=10.0 x=PAD y=LIST_Y />
                <AnatomyPart height=BAR_H name="item" rx=RX side=AnatomySide::End tone=AnatomyTone::Emphasis width=BAR_W x=LIST_X y=LIST_Y>
                    <AnatomyText font_size=18.0 pad_x=16.0>"Introduction"</AnatomyText>
                </AnatomyPart>
                <AnatomyPart height=BAR_H label="" rx=RX tone=AnatomyTone::Surface width=BAR_W x=LIST_X y=row(1.0) />
                <AnatomyPart height=BAR_H label="" rx=RX tone=AnatomyTone::Surface width=BAR_W x=LIST_X y=row(2.0) />
                <AnatomyPart callout=AnatomyCallout::Elbow height=BAR_H name="link" rx=RX side=AnatomySide::Bottom tone=AnatomyTone::Surface width=BAR_W x=LIST_X y=row(3.0) />
            </AnatomyPart>
        </Anatomy>
    }
}
// </toc>
