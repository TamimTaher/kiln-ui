use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::collapsible::*;
use crate::ui::dropdown_menu::*;
use crate::ui::popover::{Align, Side};
use crate::ui::sidebar::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sidebar",
    group: "Navigation",
    title: "Sidebar",
    icon: crate::icons::NAV_SIDEBAR,
    summary: "An app sidebar: grouped links and menus in a rail that collapses to icons or slides off screen, toggled by a button or Ctrl+B.",
    intro: "A sidebar holds an app's main navigation in a rail down the side of the page: groups of links, a workspace switcher at the top, the account menu at the bottom. It folds to a strip of icons or slides away, and the page takes back the room. Reach for it when a product has more destinations than fit across a header. A site with a handful of top-level pages is better served by a Navigation Menu, and a phone app with four or five sections by Bottom Navigation.",
    file: "src/ui/sidebar.rs",
    source: include_str!("../ui/sidebar.rs"),
    depends: &["button", "dialog", "drawer", "dropdown-menu", "popover", "sheet"],
    extra_files: &[
        ("src/ui/motion_highlight.rs", include_str!("../ui/motion_highlight.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::sidebar::*;

view! {
    <SidebarProvider>
        <Sidebar collapsible=Collapsible::Icon>
            <SidebarContent>
                <SidebarGroup>
                    <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <SidebarMenuButton href="#" tooltip="Playground"><Icon d=SQUARE_TERMINAL /><span>"Playground"</span></SidebarMenuButton>
                        </SidebarMenuItem>
                    </SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
        </Sidebar>
        <SidebarInset><SidebarTrigger /></SidebarInset>
    </SidebarProvider>
}"##,
    a11y: "Each row is a real link or button, so it sits in the tab order and Enter follows or presses it. SidebarTrigger is a button named Toggle Sidebar. Collapsed to icons, a row keeps its label as its accessible name, and the `tooltip` you give it shows that label beside the icon. Below 768px the sidebar opens as a modal sheet, which keeps focus inside until Escape or a press outside closes it. Two things are left to you. The sidebar renders no `nav` element, so put one with an `aria-label` around the groups of links. And `active` only changes how a row looks, so add `aria-current=\"page\"` to the link for the page that is open.",
    keys: &[
        ("Tab", "Moves focus to the next link or button in the sidebar, and from the last one on into the page."),
        ("Shift+Tab", "Moves focus to the previous link or button."),
        ("Enter", "Follows the focused link, or presses the focused button, such as a row that opens its sub-items or a menu."),
        ("Space", "Presses the focused button. Links don't respond to it."),
        ("Ctrl+B", "Opens or closes the sidebar from anywhere on the page, or Cmd+B on a Mac. A rich-text editor keeps the keys for bold. Set `shortcut` to false on SidebarProvider to turn it off."),
    ],
    demos: &[
        ("animated", "Animated", "Hover or focus a navigation row to move the shared highlight. Open Projects to show staggered links, or collapse the rail to see its labels fade out."),
        (
        "rtl",
        "RTL",
        "The full app shell in Arabic or Hebrew. The rail floats at the right on wider screens and opens from that edge on phones.",
    )],
    demo_source: include_str!("sidebar.rs"),
    render,
    api: &[
        (
            "SidebarProvider",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("default_open", "bool", "true", "Whether it starts open."),
                ("shortcut", "bool", "true", "Ctrl+B (Cmd+B) toggles it."),
            ],
        ),
        (
            "Sidebar",
            &[
                ("side", "SidebarSide", "Start", "`Start` or `End` of the line."),
                ("variant", "SidebarVariant", "Sidebar", "`Floating` or `Inset` for a gap around it."),
                ("animated", "bool", "false", "Softens the sidebar width and position transitions."),
                ("collapsible", "Collapsible", "Offcanvas", "`Icon` folds to icons, `None` never collapses."),
            ],
        ),
        (
            "SidebarMenuButton",
            &[
                ("size", "MenuButtonSize", "Default", "`Sm`, `Default` or `Lg`."),
                ("active", "bool", "false", "Marks the row as current."),
                ("tooltip", "Option<String>", "None", "Shown beside the icon while the sidebar is folded."),
                ("href", "Option<String>", "None", "Makes it a link."),
            ],
        ),
        ("sidebar_menu_action_class(show_on_hover)", &[("show_on_hover", "bool", "", "The look of a row's action button; hidden until the row is hovered or focused.")]),
        ("SidebarMenu", &[("animated", "bool", "false", "Moves a highlight between hovered and focused rows.")]),
        ("SidebarMenuSub", &[("stagger", "bool", "false", "Reveals sub-items in order when a surrounding Collapsible opens.")]),
        ("SidebarMenuSubButton", &[("href", "String", "required", "Where it goes."), ("active", "bool", "false", "Marks it as current.")]),
        (
            "SidebarTrigger / SidebarRail / SidebarInset / SidebarHeader / SidebarFooter / SidebarContent / SidebarGroup / SidebarGroupLabel / SidebarMenu / SidebarMenuItem / SidebarMenuSub",
            &[("class", "String", "\"\"", "Extra classes.")],
        ),
    ],
};

demos!(hero, animated, rtl);

// <hero>
/// The words of the app shell, so the same shell can be drawn in another
/// language.
struct Text {
    sidebar_label: &'static str,
    toggle: &'static str,
    teams: [(&'static str, &'static str, &'static str); 3],
    teams_label: &'static str,
    add_team: &'static str,
    platform: &'static str,
    nav: [(&'static str, &'static str, [&'static str; 4]); 4],
    projects_label: &'static str,
    projects: [(&'static str, &'static str); 3],
    more: &'static str,
    project_actions: [&'static str; 3],
    user: [&'static str; 5],
}

const ENGLISH: Text = Text {
    sidebar_label: "Sidebar",
    toggle: "Toggle Sidebar",
    teams: [(GALLERY_VERTICAL_END, "Acme Inc", "Enterprise"), (AUDIO_WAVEFORM, "Acme Corp.", "Startup"), (COMMAND, "Evil Corp.", "Free")],
    teams_label: "Teams",
    add_team: "Add team",
    platform: "Platform",
    nav: [
        (SQUARE_TERMINAL, "Playground", ["History", "Starred", "Settings", ""]),
        (BOT, "Models", ["Genesis", "Explorer", "Quantum", ""]),
        (BOOK_OPEN, "Documentation", ["Introduction", "Get Started", "Tutorials", "Changelog"]),
        (SETTINGS_2, "Settings", ["General", "Team", "Billing", "Limits"]),
    ],
    projects_label: "Projects",
    projects: [(FRAME, "Design Engineering"), (PIE_CHART, "Sales & Marketing"), (MAP, "Travel")],
    more: "More",
    project_actions: ["View Project", "Share Project", "Delete Project"],
    user: ["Upgrade to Pro", "Account", "Billing", "Notifications", "Log out"],
};

fn shell(text: &'static Text, variant: SidebarVariant) -> impl IntoView {
    let team = RwSignal::new(0usize);
    view! {
        <div class="relative h-[400px] w-full overflow-hidden rounded-xl border border-border">
            <SidebarProvider class="h-full min-h-0 overflow-hidden" shortcut=false>
                <Sidebar class="absolute" collapsible=Collapsible::Icon variant=variant mobile_label=text.sidebar_label>
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <DropdownMenu>
                                    <DropdownMenuTrigger plain=true class=sidebar_menu_button_class(MenuButtonSize::Lg)>
                                        <div class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-white">
                                            {move || view! { <Icon d=text.teams[team.get()].0 /> }}
                                        </div>
                                        <div class="grid flex-1 text-start text-sm leading-tight">
                                            <span class="truncate font-medium">{move || text.teams[team.get()].1}</span>
                                            <span class="truncate text-xs">{move || text.teams[team.get()].2}</span>
                                        </div>
                                        <span class="ms-auto flex"><Icon d=CHEVRONS_UP_DOWN /></span>
                                    </DropdownMenuTrigger>
                                    <DropdownMenuContent side=Side::InlineEnd class="min-w-56 rounded-lg">
                                        <DropdownMenuGroup>
                                            <DropdownMenuGroupLabel class="text-xs text-muted-foreground">{text.teams_label}</DropdownMenuGroupLabel>
                                            {text
                                                .teams
                                                .iter()
                                                .enumerate()
                                                .map(|(i, (logo, name, _))| {
                                                    view! {
                                                        <DropdownMenuItem class="gap-2 p-2" on:click=move |_| team.set(i)>
                                                            <div class="flex size-6 items-center justify-center rounded-md border border-border [&_svg]:size-3.5!"><Icon d=*logo /></div>
                                                            {*name}
                                                            <DropdownMenuShortcut><bdi dir="ltr">{format!("⌘{}", i + 1)}</bdi></DropdownMenuShortcut>
                                                        </DropdownMenuItem>
                                                    }
                                                })
                                                .collect_view()}
                                        </DropdownMenuGroup>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem class="gap-2 p-2">
                                            <div class="flex size-6 items-center justify-center rounded-md border border-border bg-transparent"><Icon d=PLUS /></div>
                                            <div class="font-medium text-muted-foreground">{text.add_team}</div>
                                        </DropdownMenuItem>
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarGroupLabel>{text.platform}</SidebarGroupLabel>
                            <SidebarMenu>
                                {text
                                    .nav
                                    .iter()
                                    .enumerate()
                                    .map(|(i, (icon, title, items))| {
                                        let open = RwSignal::new(i == 0);
                                        view! {
                                            <Collapsible open=open class="group/collapsible">
                                                <SidebarMenuItem>
                                                    <SidebarMenuButton
                                                        tooltip=*title
                                                        attr:aria-expanded=move || open.get().to_string()
                                                        on:click=move |_| open.update(|o| *o = !*o)
                                                    >
                                                        <Icon d=*icon />
                                                        <span>{*title}</span>
                                                        <span class="ms-auto flex group-data-open/collapsible:rotate-90 rtl:rotate-180 rtl:group-data-open/collapsible:rotate-90">
                                                            <Icon d=CHEVRON_RIGHT />
                                                        </span>
                                                    </SidebarMenuButton>
                                                    <CollapsibleContent>
                                                        <SidebarMenuSub>
                                                            {items
                                                                .iter()
                                                                .filter(|s| !s.is_empty())
                                                                .map(|sub| view! { <SidebarMenuSubItem><SidebarMenuSubButton href="#"><span>{*sub}</span></SidebarMenuSubButton></SidebarMenuSubItem> })
                                                                .collect_view()}
                                                        </SidebarMenuSub>
                                                    </CollapsibleContent>
                                                </SidebarMenuItem>
                                            </Collapsible>
                                        }
                                    })
                                    .collect_view()}
                            </SidebarMenu>
                        </SidebarGroup>
                        <SidebarGroup class="group-data-[collapsible=icon]:hidden">
                            <SidebarGroupLabel>{text.projects_label}</SidebarGroupLabel>
                            <SidebarMenu>
                                {text
                                    .projects
                                    .iter()
                                    .map(|(icon, name)| {
                                        view! {
                                            <SidebarMenuItem>
                                                <SidebarMenuButton href="#"><Icon d=*icon /><span>{*name}</span></SidebarMenuButton>
                                                <DropdownMenu>
                                                    <DropdownMenuTrigger plain=true class=sidebar_menu_action_class(true) attr:data-sidebar="menu-action">
                                                        <Icon d=ELLIPSIS />
                                                        <span class="sr-only">{text.more}</span>
                                                    </DropdownMenuTrigger>
                                                    <DropdownMenuContent side=Side::InlineEnd class="w-48 rounded-lg">
                                                        <DropdownMenuItem><span class="flex text-muted-foreground"><Icon d=FOLDER /></span><span>{text.project_actions[0]}</span></DropdownMenuItem>
                                                        <DropdownMenuItem><span class="flex text-muted-foreground"><Icon d=FORWARD /></span><span>{text.project_actions[1]}</span></DropdownMenuItem>
                                                        <DropdownMenuSeparator />
                                                        <DropdownMenuItem><span class="flex text-muted-foreground"><Icon d=TRASH /></span><span>{text.project_actions[2]}</span></DropdownMenuItem>
                                                    </DropdownMenuContent>
                                                </DropdownMenu>
                                            </SidebarMenuItem>
                                        }
                                    })
                                    .collect_view()}
                                <SidebarMenuItem>
                                    <SidebarMenuButton class="text-foreground/70"><Icon d=ELLIPSIS /><span>{text.more}</span></SidebarMenuButton>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <SidebarFooter>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <DropdownMenu>
                                    <DropdownMenuTrigger plain=true class=sidebar_menu_button_class(MenuButtonSize::Lg)>
                                        <img src="https://github.com/shadcn.png" alt="shadcn" class="size-8 rounded-lg" />
                                        <div class="grid flex-1 text-start text-sm leading-tight">
                                            <span class="truncate font-medium">"shadcn"</span>
                                            <span class="truncate text-xs">"m@example.com"</span>
                                        </div>
                                        <span class="ms-auto flex"><Icon d=CHEVRONS_UP_DOWN /></span>
                                    </DropdownMenuTrigger>
                                    <DropdownMenuContent side=Side::InlineEnd align=Align::End class="min-w-56 rounded-lg">
                                        <div class="flex items-center gap-2 px-1 py-1.5 text-start text-sm">
                                            <img src="https://github.com/shadcn.png" alt="shadcn" class="size-8 rounded-lg" />
                                            <div class="grid flex-1 text-start text-sm leading-tight">
                                                <span class="truncate font-medium">"shadcn"</span>
                                                <span class="truncate text-xs">"m@example.com"</span>
                                            </div>
                                        </div>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem><Icon d=SPARKLES />{text.user[0]}</DropdownMenuItem>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuGroup>
                                            <DropdownMenuItem><Icon d=BADGE_CHECK />{text.user[1]}</DropdownMenuItem>
                                            <DropdownMenuItem><Icon d=CREDIT_CARD />{text.user[2]}</DropdownMenuItem>
                                            <DropdownMenuItem><Icon d=BELL />{text.user[3]}</DropdownMenuItem>
                                        </DropdownMenuGroup>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem><Icon d=LOG_OUT />{text.user[4]}</DropdownMenuItem>
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarFooter>
                    <SidebarRail attr:aria-label=text.toggle attr:title=text.toggle />
                </Sidebar>
                <SidebarInset>
                    <header class="flex h-16 shrink-0 items-center gap-2 transition-[width,height] ease-linear group-has-data-[collapsible=icon]/sidebar-wrapper:h-12">
                        <div class="flex items-center gap-2 px-4"><SidebarTrigger class="-ms-1" attr:aria-label=text.toggle /></div>
                    </header>
                </SidebarInset>
            </SidebarProvider>
        </div>
    }
}

fn hero() -> impl IntoView {
    shell(&ENGLISH, SidebarVariant::Sidebar)
}
// </hero>

// <rtl>
// Include demo: hero
const ARABIC: Text = Text {
    sidebar_label: "القائمة الجانبية",
    toggle: "تبديل القائمة الجانبية",
    teams: [(GALLERY_VERTICAL_END, "شركة أكمي", "المؤسسة"), (AUDIO_WAVEFORM, "Acme Corp.", "ناشئة"), (COMMAND, "Evil Corp.", "مجاني")],
    teams_label: "الفرق",
    add_team: "إضافة فريق",
    platform: "المنصة",
    nav: [
        (SQUARE_TERMINAL, "ملعب", ["السجل", "المميز", "الإعدادات", ""]),
        (BOT, "النماذج", ["جينيسيس", "إكسبلورر", "كوانتوم", ""]),
        (BOOK_OPEN, "التوثيق", ["مقدمة", "ابدأ", "الدروس", "سجل التغييرات"]),
        (SETTINGS_2, "الإعدادات", ["عام", "الفريق", "الفوترة", "الحدود"]),
    ],
    projects_label: "المشاريع",
    projects: [(FRAME, "هندسة التصميم"), (PIE_CHART, "المبيعات والتسويق"), (MAP, "السفر")],
    more: "المزيد",
    project_actions: ["عرض المشروع", "مشاركة المشروع", "حذف المشروع"],
    user: ["ترقية إلى Pro", "الحساب", "الفوترة", "الإشعارات", "تسجيل الخروج"],
};

const HEBREW: Text = Text {
    sidebar_label: "סרגל הצד",
    toggle: "הצגה או הסתרה של סרגל הצד",
    teams: [(GALLERY_VERTICAL_END, "סטודיו הרציף", "ארגון"), (AUDIO_WAVEFORM, "סטודיו קו", "צוות קטן"), (COMMAND, "הסדנה", "חינם")],
    teams_label: "צוותים",
    add_team: "הוספת צוות",
    platform: "סביבת עבודה",
    nav: [
        (SQUARE_TERMINAL, "סביבת ניסוי", ["היסטוריה", "מועדפים", "הגדרות", ""]),
        (BOT, "מודלים", ["בראשית", "סייר", "קוונטום", ""]),
        (BOOK_OPEN, "תיעוד", ["מבוא", "צעדים ראשונים", "מדריכים", "יומן שינויים"]),
        (SETTINGS_2, "הגדרות", ["כללי", "צוות", "חיוב", "מגבלות"]),
    ],
    projects_label: "פרויקטים",
    projects: [(FRAME, "הנדסת עיצוב"), (PIE_CHART, "מכירות ושיווק"), (MAP, "נסיעות")],
    more: "עוד",
    project_actions: ["הצגת הפרויקט", "שיתוף הפרויקט", "מחיקת הפרויקט"],
    user: ["שדרוג ל־Pro", "חשבון", "חיוב", "התראות", "יציאה"],
};

fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="w-full min-w-0">
            {shell(lang.text(&ARABIC, &HEBREW), SidebarVariant::Floating)}
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <div class="relative h-60 w-full max-w-lg overflow-hidden rounded-xl border border-border">
            <SidebarProvider shortcut=false class="h-full min-h-0 [--sidebar-width:10rem]!">
                <Sidebar animated=true collapsible=Collapsible::Icon>
                    <SidebarContent><SidebarGroup><SidebarMenu animated=true>
                        <SidebarMenuItem>
                            <Collapsible animated=true>
                                <CollapsibleTrigger class=sidebar_menu_button_class(MenuButtonSize::Default) attr:aria-label="Projects">
                                    <Icon d=FOLDER /><span data-sidebar-label="" class="flex-1 truncate">"Projects"</span>
                                    <span data-sidebar-label="" class="group-data-[collapsible=icon]:hidden group-data-open/collapsible:rotate-90 rtl:rotate-180 motion-safe:transition-transform"><Icon d=CHEVRON_RIGHT /></span>
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <SidebarMenuSub stagger=true>
                                        <SidebarMenuSubItem><SidebarMenuSubButton href="/sidebar#animated">"All projects"</SidebarMenuSubButton></SidebarMenuSubItem>
                                        <SidebarMenuSubItem><SidebarMenuSubButton href="/sidebar#animated">"Shared"</SidebarMenuSubButton></SidebarMenuSubItem>
                                        <SidebarMenuSubItem><SidebarMenuSubButton href="/sidebar#animated">"Archive"</SidebarMenuSubButton></SidebarMenuSubItem>
                                    </SidebarMenuSub>
                                </CollapsibleContent>
                            </Collapsible>
                        </SidebarMenuItem>
                        <SidebarMenuItem><SidebarMenuButton tooltip="Calendar"><Icon d=CALENDAR /><span>"Calendar"</span></SidebarMenuButton></SidebarMenuItem>
                        <SidebarMenuItem><SidebarMenuButton tooltip="Settings"><Icon d=SETTINGS /><span>"Settings"</span></SidebarMenuButton></SidebarMenuItem>
                    </SidebarMenu></SidebarGroup></SidebarContent>
                </Sidebar>
                <SidebarInset class="p-3"><SidebarTrigger /></SidebarInset>
            </SidebarProvider>
        </div>
    }
}
// </animated>
