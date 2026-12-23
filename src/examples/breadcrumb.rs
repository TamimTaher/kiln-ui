//! Examples of Breadcrumb: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, FILE, FOLDER, HOUSE, SLASH};
use crate::ui::breadcrumb::{Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator};
use crate::ui::button::{Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::select::{Select, SelectSize};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "breadcrumb",
    title: "Breadcrumb",
    summary: "The trail back to the top of a site: with a border, other separators, icons, a menu or a select in the middle, and a home icon in place of the word.",
    examples: &[
        ("breadcrumb-with-border-home-icon", "Breadcrumb with Border Home Icon", "Home Icon", "The trail inside a rounded border that hugs it. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-border-standard", "Breadcrumb with Border Standard", "Standard", "The trail inside a rounded border that hugs it."),
        ("breadcrumb-with-bullet-separator-home-icon", "Breadcrumb with Bullet Separator Home Icon", "Home Icon", "A bullet between the crumbs in place of the chevron. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-bullet-separator-standard", "Breadcrumb with Bullet Separator Standard", "Standard", "A bullet between the crumbs in place of the chevron."),
        ("breadcrumb-with-dropdown-home-icon", "Breadcrumb with Dropdown Home Icon", "Home Icon", "A folder button in the trail that opens a menu of the pages in between. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-dropdown-standard", "Breadcrumb with Dropdown Standard", "Standard", "A folder button in the trail that opens a menu of the pages in between."),
        ("breadcrumb-with-ellipsis-home-icon", "Breadcrumb with Ellipsis Home Icon", "Home Icon", "An ellipsis standing in for the middle of a long trail. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-ellipsis-standard", "Breadcrumb with Ellipsis Standard", "Standard", "An ellipsis standing in for the middle of a long trail."),
        ("breadcrumb-with-icons-home-icon", "Breadcrumb with Icons Home Icon", "Home Icon", "A folder icon beside each section and a file icon beside the current page. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-icons-standard", "Breadcrumb with Icons Standard", "Standard", "A folder icon beside each section and a file icon beside the current page."),
        ("breadcrumb-with-select-home-icon", "Breadcrumb with Select Home Icon", "Home Icon", "A select in the trail for moving between sibling sections. It is wired to nothing here. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-select-standard", "Breadcrumb with Select Standard", "Standard", "A select in the trail for moving between sibling sections. It is wired to nothing here."),
        ("breadcrumb-with-slash-separator-home-icon", "Breadcrumb with Slash Separator Home Icon", "Home Icon", "A slash between the crumbs, like a file path. Home is an icon here, with the word kept for screen readers."),
        ("breadcrumb-with-slash-separator-standard", "Breadcrumb with Slash Separator Standard", "Standard", "A slash between the crumbs, like a file path."),
    ],
    source: include_str!("breadcrumb.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "breadcrumb-with-border-home-icon" => breadcrumb_with_border_home_icon().into_any(),
        "breadcrumb-with-border-standard" => breadcrumb_with_border_standard().into_any(),
        "breadcrumb-with-bullet-separator-home-icon" => breadcrumb_with_bullet_separator_home_icon().into_any(),
        "breadcrumb-with-bullet-separator-standard" => breadcrumb_with_bullet_separator_standard().into_any(),
        "breadcrumb-with-dropdown-home-icon" => breadcrumb_with_dropdown_home_icon().into_any(),
        "breadcrumb-with-dropdown-standard" => breadcrumb_with_dropdown_standard().into_any(),
        "breadcrumb-with-ellipsis-home-icon" => breadcrumb_with_ellipsis_home_icon().into_any(),
        "breadcrumb-with-ellipsis-standard" => breadcrumb_with_ellipsis_standard().into_any(),
        "breadcrumb-with-icons-home-icon" => breadcrumb_with_icons_home_icon().into_any(),
        "breadcrumb-with-icons-standard" => breadcrumb_with_icons_standard().into_any(),
        "breadcrumb-with-select-home-icon" => breadcrumb_with_select_home_icon().into_any(),
        "breadcrumb-with-select-standard" => breadcrumb_with_select_standard().into_any(),
        "breadcrumb-with-slash-separator-home-icon" => breadcrumb_with_slash_separator_home_icon().into_any(),
        "breadcrumb-with-slash-separator-standard" => breadcrumb_with_slash_separator_standard().into_any(),
        _ => ().into_any(),
    }
}

// <breadcrumb-with-border-home-icon>
fn breadcrumb_with_border_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb class="w-fit rounded-lg border px-3 py-1.5">
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-border-home-icon>

// <breadcrumb-with-border-standard>
fn breadcrumb_with_border_standard() -> impl IntoView {
    view! {
        <Breadcrumb class="w-fit rounded-lg border px-3 py-1.5">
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
// </breadcrumb-with-border-standard>

// <breadcrumb-with-bullet-separator-home-icon>
fn breadcrumb_with_bullet_separator_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>"•"</BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator>"•"</BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-bullet-separator-home-icon>

// <breadcrumb-with-bullet-separator-standard>
fn breadcrumb_with_bullet_separator_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator>"•"</BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator>"•"</BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-bullet-separator-standard>

// <breadcrumb-with-dropdown-home-icon>
fn breadcrumb_with_dropdown_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm>
                            <Icon d=FOLDER />
                            <span class="sr-only">"More pages"</span>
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
// </breadcrumb-with-dropdown-home-icon>

// <breadcrumb-with-dropdown-standard>
fn breadcrumb_with_dropdown_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm>
                            <Icon d=FOLDER />
                            <span class="sr-only">"More pages"</span>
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
// </breadcrumb-with-dropdown-standard>

// <breadcrumb-with-ellipsis-home-icon>
fn breadcrumb_with_ellipsis_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbEllipsis /></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-ellipsis-home-icon>

// <breadcrumb-with-ellipsis-standard>
fn breadcrumb_with_ellipsis_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbEllipsis /></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-ellipsis-standard>

// <breadcrumb-with-icons-home-icon>
fn breadcrumb_with_icons_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#" class="flex items-center gap-1.5 [&_svg]:size-4"><Icon d=FOLDER />"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage class="flex items-center gap-1.5 [&_svg]:size-4"><Icon d=FILE />"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-icons-home-icon>

// <breadcrumb-with-icons-standard>
fn breadcrumb_with_icons_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#" class="flex items-center gap-1.5 [&_svg]:size-4"><Icon d=FOLDER />"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbLink href="#" class="flex items-center gap-1.5 [&_svg]:size-4"><Icon d=FOLDER />"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage class="flex items-center gap-1.5 [&_svg]:size-4"><Icon d=FILE />"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-icons-standard>

// <breadcrumb-with-select-home-icon>
fn breadcrumb_with_select_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <Select label="Section" size=SelectSize::Sm>
                        <option value="components">"Components"</option>
                        <option value="documentation">"Documentation"</option>
                        <option value="themes">"Themes"</option>
                    </Select>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-select-home-icon>

// <breadcrumb-with-select-standard>
fn breadcrumb_with_select_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <Select label="Section" size=SelectSize::Sm>
                        <option value="components">"Components"</option>
                        <option value="documentation">"Documentation"</option>
                        <option value="themes">"Themes"</option>
                    </Select>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-select-standard>

// <breadcrumb-with-slash-separator-home-icon>
fn breadcrumb_with_slash_separator_home_icon() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="flex [&_svg]:size-4"><Icon d=HOUSE /><span class="sr-only">"Home"</span></BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=SLASH /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=SLASH /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-slash-separator-home-icon>

// <breadcrumb-with-slash-separator-standard>
fn breadcrumb_with_slash_separator_standard() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem><BreadcrumbLink href="#">"Home"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=SLASH /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbLink href="#">"Components"</BreadcrumbLink></BreadcrumbItem>
                <BreadcrumbSeparator><Icon d=SLASH /></BreadcrumbSeparator>
                <BreadcrumbItem><BreadcrumbPage>"Breadcrumb"</BreadcrumbPage></BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
// </breadcrumb-with-slash-separator-standard>
