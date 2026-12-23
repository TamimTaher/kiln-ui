use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::prose::Prose;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "prose",
    group: "Typography",
    title: "Prose",
    icon: crate::icons::NAV_PROSE,
    summary: "A typography wrapper that styles rendered Markdown and CMS HTML by element, plus Tailwind classes for each heading, list and table.",
    intro: "Prose is for markup you can't put classes on: Markdown rendered to HTML, a body field from a CMS, a changelog. Wrap it once, and a stylesheet styles the headings, paragraphs, lists, tables and quotes inside by their element, as in the preview. The demos after it are the other half: the Tailwind classes for each element on a page you build by hand. Put code that runs past one line in a Code Block, which adds a title, a copy button and line numbers.",
    file: "src/ui/prose.rs",
    source: include_str!("../ui/prose.rs"),
    depends: &[],
    extra_files: &[("src/ui/prose.css", include_str!("../ui/prose.css")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::prose::Prose;

// Import src/ui/prose.css from your Tailwind entry. Everything inside is
// plain markup with no classes; the rules apply under the typeset class.
view! {
    <Prose>
        <h2>"Release notes"</h2>
        <p>"Version 2.4 adds CSV export to every table and fixes the date filter."</p>
        <ul>
            <li>"Export any table as CSV"</li>
            <li>"Filter dates in your own time zone"</li>
        </ul>
    </Prose>
}"#,
    a11y: "Prose adds no role and takes no focus. It renders a div, so screen readers meet the elements inside as they are, and the styles key on those same elements. A heading has to be a real h1 to h6 to look like one and to show up in the page's outline. Markdown's # becomes an h1, which gives a page that already has a title a second one, so start the content at ## or shift the levels in your Markdown renderer.",
    keys: &[],
    demos: &[
        ("h1", "H1", "The article title, Taxing Laughter: The Joke Tax Chronicles, at text-4xl and extrabold with tight tracking. text-balance evens out its wrapped lines, and scroll-m-20 keeps it clear of a sticky header when a link jumps to it. The centering belongs to this demo only."),
        ("h2", "H2", "A section heading at text-3xl and semibold, with a bottom border and pb-2 that rule off the next part. Give it a top margin, as the RTL article does with mt-10, and first:mt-0 drops it when the heading opens its column."),
        ("h3", "H3", "A subsection heading, The Joke Tax, at text-2xl and semibold with no rule under it, so it doesn't read as another H2. Reach for it when a section has parts of its own."),
        ("h4", "H4", "The smallest heading here, at text-xl and semibold. Use it inside an H3 section when a part still needs a title in the outline; when the words are only emphasis, the Large style gives them weight and stays out of the outline."),
        ("p", "P", "One paragraph at leading-7, with an mt-6 top margin only when it isn't the first child, which keeps it tight under its heading and spaced from the paragraph before. Use the Lead style for the larger, muted sentence under a title."),
        ("blockquote", "Blockquote", "The king's line about paying for jokes, in italic with a 2px left border and pl-6 of inset. Use it for a quotation, and an Alert for a warning or a tip. The border sits on the physical left, so the RTL demo switches to border-s-2 and ps-6."),
        ("table", "Table", "The king's treasury against the people's mood: three rows under a bold header row, every cell bordered and the even rows muted. The wrapper scrolls, so a table wider than its column scrolls sideways inside it. Use a Table component for data people sort and scan."),
        ("list", "List", "The three joke tax rates as a disc list, indented with ml-6 and spaced with mt-2 between items. Use it for rules and rates that should scan, and an ordered list with the same spacing for steps."),
        ("inline_code", "Inline code", "A package name on a muted chip in a monospace font at text-sm and semibold, with a little padding. Use it for a name inside a sentence, and a Code Block for anything past one line."),
        ("lead", "Lead", "The sentence under a title that says what the page is about, at text-xl in the muted color. Use one per page, before the body starts."),
        ("large", "Large", "The question Are you absolutely sure? at text-lg and semibold. It's a div, not a heading, so it stays out of the outline: use it for a line that needs weight without naming a section."),
        ("small", "Small", "The label Email address in a small element at text-sm and medium weight, with leading-none. When the text names a form control, use a Label, so a click on it reaches the control."),
        ("muted", "Muted", "The hint Enter your email address. at text-sm in the muted color, the line under a field. Inside a form, the Field component has a description part for this same line."),
        ("rtl", "RTL", "Read a short article in Arabic or Hebrew. Headings, list markers, quotation borders, and table cells follow the reading direction."),
    ],
    demo_source: include_str!("prose.rs"),
    render,
    api: &[("Prose", &[("class", "String", "\"\"", "Extra classes, such as a width.")])],
};

demos!(hero, h1, h2, h3, h4, p, blockquote, table, list, inline_code, lead, large, small, muted, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Prose>
            <h2>"The Joke Tax Chronicles"</h2>
            <p>"Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne. One day, his advisors came to him with a problem: the kingdom was running out of money."</p>
            <h3>"The King's Plan"</h3>
            <p>"The king thought long and hard, and finally came up with "<a href="#">"a brilliant plan"</a>": he would tax the jokes in the kingdom."</p>
            <blockquote>"\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""</blockquote>
            <h3>"The Joke Tax"</h3>
            <p>"The king's subjects were not amused. They grumbled and complained, but the king was firm:"</p>
            <ul>
                <li>"1st level of puns: 5 gold coins"</li>
                <li>"2nd level of jokes: 10 gold coins"</li>
                <li>"3rd level of one-liners: 20 gold coins"</li>
            </ul>
            <table>
                <thead>
                    <tr>
                        <th>"King's Treasury"</th>
                        <th>"People's happiness"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr><td>"Empty"</td><td>"Overflowing"</td></tr>
                    <tr><td>"Modest"</td><td>"Satisfied"</td></tr>
                    <tr><td>"Full"</td><td>"Ecstatic"</td></tr>
                </tbody>
            </table>
            <p>"The king, seeing how much happier his subjects were, repealed the joke tax, and the kingdom lived happily ever after."</p>
        </Prose>
    }
}
// </hero>

// <h1>
fn h1() -> impl IntoView {
    view! { <h1 class="scroll-m-20 text-balance text-center text-4xl font-extrabold tracking-tight">"Taxing Laughter: The Joke Tax Chronicles"</h1> }
}
// </h1>

// <h2>
fn h2() -> impl IntoView {
    view! { <h2 class="scroll-m-20 border-b pb-2 text-3xl font-semibold tracking-tight first:mt-0">"The People of the Kingdom"</h2> }
}
// </h2>

// <h3>
fn h3() -> impl IntoView {
    view! { <h3 class="scroll-m-20 text-2xl font-semibold tracking-tight">"The Joke Tax"</h3> }
}
// </h3>

// <h4>
fn h4() -> impl IntoView {
    view! { <h4 class="scroll-m-20 text-xl font-semibold tracking-tight">"People stopped telling jokes"</h4> }
}
// </h4>

// <p>
fn p() -> impl IntoView {
    view! { <p class="leading-7 [&:not(:first-child)]:mt-6">"The king, seeing how much happier his subjects were, realized the error of his ways and repealed the joke tax."</p> }
}
// </p>

// <blockquote>
fn blockquote() -> impl IntoView {
    view! { <blockquote class="mt-6 border-l-2 pl-6 italic">"\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""</blockquote> }
}
// </blockquote>

// <table>
/// The treasury and the people's mood, in cells that align with `align`.
const CELL: &str = "border px-4 py-2 text-left [&[align=center]]:text-center [&[align=right]]:text-right";
const ROW: &str = "m-0 border-t p-0 even:bg-muted";

fn table() -> impl IntoView {
    let rows = [("Empty", "Overflowing"), ("Modest", "Satisfied"), ("Full", "Ecstatic")];
    view! {
        <div class="my-6 w-full overflow-y-auto">
            <table class="w-full">
                <thead>
                    <tr class=ROW>
                        <th class=format!("{CELL} font-bold")>"King's Treasury"</th>
                        <th class=format!("{CELL} font-bold")>"People's happiness"</th>
                    </tr>
                </thead>
                <tbody>
                    {rows.map(|(a, b)| view! { <tr class=ROW><td class=CELL>{a}</td><td class=CELL>{b}</td></tr> }).collect_view()}
                </tbody>
            </table>
        </div>
    }
}
// </table>

// <list>
fn list() -> impl IntoView {
    view! {
        <ul class="my-6 ml-6 list-disc [&>li]:mt-2">
            <li>"1st level of puns: 5 gold coins"</li>
            <li>"2nd level of jokes: 10 gold coins"</li>
            <li>"3rd level of one-liners : 20 gold coins"</li>
        </ul>
    }
}
// </list>

// <inline_code>
fn inline_code() -> impl IntoView {
    view! { <code class="relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold">"@radix-ui/react-alert-dialog"</code> }
}
// </inline_code>

// <lead>
fn lead() -> impl IntoView {
    view! { <p class="text-xl text-muted-foreground">"A modal dialog that interrupts the user with important content and expects a response."</p> }
}
// </lead>

// <large>
fn large() -> impl IntoView {
    view! { <div class="text-lg font-semibold">"Are you absolutely sure?"</div> }
}
// </large>

// <small>
fn small() -> impl IntoView {
    view! { <small class="text-sm font-medium leading-none">"Email address"</small> }
}
// </small>

// <muted>
fn muted() -> impl IntoView {
    view! { <p class="text-sm text-muted-foreground">"Enter your email address."</p> }
}
// </muted>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let rows = [
        (lang.text("ورق قطني", "נייר כותנה"), lang.text("ملمس ناعم", "מרקם רך")),
        (lang.text("ورق معاد تدويره", "נייר ממוחזר"), lang.text("حبيبات ظاهرة", "סיבים גלויים")),
        (lang.text("ورق مصقول", "נייר מצופה"), lang.text("سطح أملس", "משטח חלק")),
    ];
    view! {
        <article dir="rtl" lang=lang.code() class="grid w-full min-w-0 max-w-xl gap-4 text-start leading-7">
                <h2 class="text-balance text-3xl font-bold tracking-tight">{lang.text("ملاحظات من ورشة الطباعة", "רשימות מסדנת הדפוס")}</h2>
                <p class="text-lg text-muted-foreground">{lang.text(
                    "يتغير أثر الحبر بتغير الورق. اختبرنا ثلاث عينات قبل طباعة غلاف المعرض.",
                    "מראה הדיו משתנה עם סוג הנייר. בדקנו שלוש דוגמאות לפני הדפסת עטיפת התערוכה.",
                )}</p>
                <h3 class="border-b pb-2 text-lg font-semibold">{lang.text("البروفة الأولى", "ההגהה הראשונה")}</h3>
                <p>{lang.text(
                    "وضعنا العينات قرب النافذة وقارناها في ضوء الصباح. بدأت التجربة بطبقة رقيقة من الحبر.",
                    "הנחנו את הדוגמאות ליד החלון והשווינו ביניהן באור הבוקר. התחלנו בשכבה דקה של דיו.",
                )}</p>
                <blockquote class="border-s-2 border-primary ps-4 text-muted-foreground">{lang.text("دعوا الورق يجف قبل اختيار اللون.", "תנו לנייר להתייבש לפני בחירת הצבע.")}</blockquote>
                <h3 class="text-lg font-semibold">{lang.text("ما نراجعه", "מה אנחנו בודקים")}</h3>
                <ul class="list-disc ps-5">
                    <li>{lang.text("وضوح الحروف الصغيرة", "קריאות האותיות הקטנות")}</li>
                    <li>{lang.text("درجة اللون بعد الجفاف", "גוון הצבע לאחר הייבוש")}</li>
                    <li>{lang.text("ملمس الطيّة عند الحافة", "מרקם הקיפול בשוליים")}</li>
                </ul>
                <table class="w-full text-sm [&_td]:border [&_td]:px-2 [&_td]:py-1 [&_th]:border [&_th]:bg-muted [&_th]:px-2 [&_th]:py-1 [&_th]:text-start">
                    <thead><tr>
                        <th scope="col">{lang.text("العينة", "הדוגמה")}</th>
                        <th scope="col">{lang.text("الملمس", "המרקם")}</th>
                    </tr></thead>
                    <tbody>
                        {rows.map(|(sample, finish)| view! { <tr><td>{sample}</td><td>{finish}</td></tr> }).collect_view()}
                    </tbody>
                </table>
                <p>{lang.text("رمز البروفة النهائية", "מזהה ההגהה הסופית")} " " <bdi dir="ltr"><code>"PR-120"</code></bdi></p>
        </article>
    }
}
// </rtl>
