use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::breadcrumb::*;
use crate::ui::button::*;
use crate::ui::dropdown_menu::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "breadcrumb",
    group: "Navigation",
    title: "Breadcrumb",
    icon: crate::icons::NAV_BREADCRUMB,
    summary: "A trail of links up through a page's parents, ending in the current page as text, with ellipsis and menu variants.",
    intro: "A breadcrumb shows where a page sits in a site, as a trail of links from the home page down through its parents, ending in the current page as plain text. It earns its place on deep pages, a product inside a category or a setting three levels into an admin, where people want to step back up. It doesn't replace the site's main navigation, which belongs in a Navigation Menu or a Sidebar.",
    file: "src/ui/breadcrumb.rs",
    source: include_str!("../ui/breadcrumb.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r##"use crate::ui::breadcrumb::*;
use crate::ui::button::*;

view! {
    <Breadcrumb>
        <BreadcrumbList>
            <BreadcrumbItem><BreadcrumbLink href="/">"Home"</BreadcrumbLink></BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
        </BreadcrumbList>
    </Breadcrumb>
}"##,
    a11y: "Breadcrumb renders a `nav` landmark named breadcrumb, and the trail inside it is an ordered list, so a screen reader can say how many levels deep the page is. The links are ordinary anchors in the tab order, with no keys of their own beyond Enter to follow one. Separators and BreadcrumbEllipsis are hidden from screen readers. BreadcrumbPage marks the end of the trail with `aria-current=\"page\"` and stays out of the tab order. The landmark's name is the English word breadcrumb, so pass a translated `label` to Breadcrumb on a page in another language.",
    keys: &[("Tab", "Moves to the next link in the trail."), ("Enter", "Follows the focused link.")],
    demos: &[
        ("basic", "Basic", "Home and Components are links, and Breadcrumb, the page you're on, sits at the end as text, with the default chevron between them. This is the shape for any trail short enough to show whole, which covers most of them. Reach for the variants below only when the path is deep or the levels need menus."),
        ("separator", "Separator", "A dot icon replaces the chevron, passed as the child of each BreadcrumbSeparator. The separator stays hidden from screen readers whatever it holds, since the list already gives the order. Use it when a chevron reads too heavy for the page or the product has a mark of its own, and keep one mark across the site."),
        ("dropdown", "Dropdown", "The middle level, Components, is a button that opens a menu of Documentation, Themes and GitHub. It's an ordinary Dropdown Menu with a `plain` trigger placed inside a BreadcrumbItem rather than a breadcrumb part. Use it when a level has siblings people often jump between, such as the other sections under one parent."),
        ("ellipsis", "Ellipsis", "Between Home and Components, BreadcrumbEllipsis stands in for the levels that don't fit. It is a mark, not a control: nothing opens when it's clicked, and screen readers skip it. Use it when the start and the end of a deep trail matter most, and switch to the Dropdown menu when people need the hidden levels."),
        ("link", "Link", "Home and Components point at pages of this site. BreadcrumbLink is a plain anchor, and the router picks up the click, so it changes page on the client instead of loading a new one. The current page stays BreadcrumbPage text either way."),
        ("rtl", "RTL", "A breadcrumb trail in Arabic or Hebrew, with the home link on the right, a menu of related pages, and then the current page."),
    ],
    demo_source: include_str!("breadcrumb.rs"),
    render,
    api: &[
        ("Breadcrumb", &[("label", "String", "\"breadcrumb\"", "The landmark's name."), ("class", "String", "\"\"", "Extra classes.")]),
        ("BreadcrumbLink", &[("href", "String", "required", "Where the link goes."), ("class", "String", "\"\"", "Extra classes.")]),
        ("BreadcrumbSeparator", &[("children", "Option<Children>", "chevron", "The mark between levels.")]),
        ("BreadcrumbList / BreadcrumbItem / BreadcrumbPage / BreadcrumbEllipsis", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, basic, separator, dropdown, ellipsis, link, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm>
                            <BreadcrumbEllipsis />
                            <span class="sr-only">"Toggle menu"</span>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                                <DropdownMenuItem>"Themes"</DropdownMenuItem>
                                <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </basic>

// <separator>
fn separator() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="/">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbLink href="/button">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </separator>

// <dropdown>
fn dropdown() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="/">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger plain=true class="flex items-center gap-1 [&_svg]:size-3.5">
                            "Components"
                            <Icon d=CHEVRON_DOWN />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                                <DropdownMenuItem>"Themes"</DropdownMenuItem>
                                <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </dropdown>

// <ellipsis>
fn ellipsis() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="/">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbEllipsis /></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="/button">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </ellipsis>

// <link>
fn link() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="/">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="/button">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </link>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code()>
            <Breadcrumb label=lang.text("مسار التنقل", "נתיב ניווט")>
                <BreadcrumbList>
                    <BreadcrumbItem><BreadcrumbLink href="/">{lang.text("الرئيسية", "דף הבית")}</BreadcrumbLink></BreadcrumbItem>
                    <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                    <BreadcrumbItem>
                        <DropdownMenu>
                            <DropdownMenuTrigger plain=true class="flex items-center gap-1 [&_svg]:size-3.5">
                                {lang.text("المكونات", "רכיבים")}
                                <Icon d=CHEVRON_DOWN />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent>
                                <DropdownMenuGroup>
                                    <DropdownMenuItem>{lang.text("التوثيق", "תיעוד")}</DropdownMenuItem>
                                    <DropdownMenuItem>{lang.text("السمات", "ערכות עיצוב")}</DropdownMenuItem>
                                    <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator><Icon d=DOT /></BreadcrumbSeparator>
                    <BreadcrumbItem><BreadcrumbPage>{lang.text("مسار التنقل", "נתיב ניווט")}</BreadcrumbPage></BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
        </div>
    }
}
// </rtl>
