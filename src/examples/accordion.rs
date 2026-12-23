//! Examples of Accordion: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHEVRON_DOWN, FILE_TEXT, FOLDER, MAIL, MAP_PIN, MINUS, PLUS, SETTINGS, USER, USERS};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::field::{Field, FieldGroup, FieldLabel};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "accordion",
    title: "Accordion",
    summary: "Sections that open one at a time: with a chevron or a plus at either end, with icons and subtitles, as separate cards, nested two levels deep, and holding a form.",
    examples: &[
        ("react-accordion-form-with-icon-sections", "Accordion Form with Icon Sections", "Form", "A long form in three sections, each led by an icon. Only one section is open at a time."),
        ("react-accordion-form-with-plus-minus-toggle", "Accordion Form with Plus/Minus Toggle", "Form", "The same three-part form, with a plus at the end of each heading that becomes a minus while its section is open."),
        ("react-accordion-with-category-icons", "Accordion with Category Icons", "Standard", "A bordered accordion of four workspace areas, each with an icon before its title."),
        ("react-accordion-with-icon-subtitle-and-chevron", "Accordion with Icon, Subtitle, and Chevron", "Subtitle", "Each heading has an icon, a title over a muted subtitle, and the chevron at the end. The first section starts open."),
        ("react-accordion-with-icons-and-plus-minus-toggle", "Accordion with Icons and Plus/Minus Toggle", "Standard", "An icon before each title and a plus at the end that becomes a minus."),
        ("react-accordion-with-icons-and-subtitle-text", "Accordion with Icons and Subtitle Text", "Subtitle", "An icon, a title and a muted subtitle on each heading, all closed to begin with."),
        ("react-accordion-with-left-chevron", "Accordion with Left Chevron", "Standard", "A shipping FAQ with the chevron before each question, where a tree's would be."),
        ("react-accordion-with-left-plus-minus-toggle", "Accordion with Left Plus/Minus Toggle", "Standard", "Onboarding steps with a plus before each one that becomes a minus while it is open."),
        ("react-accordion-with-plus-minus-toggle", "Accordion with Plus/Minus Toggle", "Standard", "A billing FAQ with a plus at the end of each question in place of the chevron."),
        ("react-accordion-with-subtitle-and-plus-minus-toggle", "Accordion with Subtitle and Plus/Minus Toggle", "Subtitle", "Help topics with a title over a muted subtitle, and a plus that becomes a minus."),
        ("react-accordion-with-subtitle-text", "Accordion with Subtitle Text", "Subtitle", "Help topics whose headings are a title over a muted subtitle, with the usual chevron."),
        ("react-full-featured-accordion", "Full Featured Accordion", "Standard", "Everything at once: an icon, a title, a subtitle and a plus that becomes a minus."),
        ("react-multi-level-accordion-with-icons", "Multi-Level Accordion with Icons", "Multi Level", "Sections with icons that open to a second accordion of guides. Each guide opens on its own."),
        ("react-multi-level-accordion-with-left-plus-trigger", "Multi-Level Accordion with Left Plus Trigger", "Multi Level", "Help topics with a plus before the title. Inside each is a second accordion of articles."),
        ("react-multi-level-accordion-with-plus-minus-trigger", "Multi-Level Accordion with Plus/Minus Trigger", "Multi Level", "Help topics with a plus at the end. The articles inside keep the chevron, so the two levels read apart."),
        ("react-multi-level-nested-accordion-component", "Multi-Level Nested Accordion", "Multi Level", "An accordion inside an accordion: topics, and under each, its articles."),
        ("react-standard-accordion-with-chevron", "Standard Accordion with Chevron", "Standard", "Three questions in a bordered list, with the chevron at the end and the first one open."),
        ("react-tab-style-accordion-component", "Tab-Style Accordion", "Tabs", "Each question is a separate rounded card, with space between them."),
        ("react-tab-style-accordion-with-left-chevron", "Tab-Style Accordion with Left Chevron", "Tabs", "Separate cards with the chevron before each title."),
        ("react-tab-style-accordion-with-left-plus-trigger", "Tab-Style Accordion with Left Plus Trigger", "Tabs", "Separate cards with a plus before each title that becomes a minus."),
        ("react-tab-style-accordion-with-plus-trigger", "Tab-Style Accordion with Plus Trigger", "Tabs", "Separate cards with a plus at the end of each title that becomes a minus."),
    ],
    source: include_str!("accordion.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "react-accordion-form-with-icon-sections" => react_accordion_form_with_icon_sections().into_any(),
        "react-accordion-form-with-plus-minus-toggle" => react_accordion_form_with_plus_minus_toggle().into_any(),
        "react-accordion-with-category-icons" => react_accordion_with_category_icons().into_any(),
        "react-accordion-with-icon-subtitle-and-chevron" => react_accordion_with_icon_subtitle_and_chevron().into_any(),
        "react-accordion-with-icons-and-plus-minus-toggle" => react_accordion_with_icons_and_plus_minus_toggle().into_any(),
        "react-accordion-with-icons-and-subtitle-text" => react_accordion_with_icons_and_subtitle_text().into_any(),
        "react-accordion-with-left-chevron" => react_accordion_with_left_chevron().into_any(),
        "react-accordion-with-left-plus-minus-toggle" => react_accordion_with_left_plus_minus_toggle().into_any(),
        "react-accordion-with-plus-minus-toggle" => react_accordion_with_plus_minus_toggle().into_any(),
        "react-accordion-with-subtitle-and-plus-minus-toggle" => react_accordion_with_subtitle_and_plus_minus_toggle().into_any(),
        "react-accordion-with-subtitle-text" => react_accordion_with_subtitle_text().into_any(),
        "react-full-featured-accordion" => react_full_featured_accordion().into_any(),
        "react-multi-level-accordion-with-icons" => react_multi_level_accordion_with_icons().into_any(),
        "react-multi-level-accordion-with-left-plus-trigger" => react_multi_level_accordion_with_left_plus_trigger().into_any(),
        "react-multi-level-accordion-with-plus-minus-trigger" => react_multi_level_accordion_with_plus_minus_trigger().into_any(),
        "react-multi-level-nested-accordion-component" => react_multi_level_nested_accordion_component().into_any(),
        "react-standard-accordion-with-chevron" => react_standard_accordion_with_chevron().into_any(),
        "react-tab-style-accordion-component" => react_tab_style_accordion_component().into_any(),
        "react-tab-style-accordion-with-left-chevron" => react_tab_style_accordion_with_left_chevron().into_any(),
        "react-tab-style-accordion-with-left-plus-trigger" => react_tab_style_accordion_with_left_plus_trigger().into_any(),
        "react-tab-style-accordion-with-plus-trigger" => react_tab_style_accordion_with_plus_trigger().into_any(),
        _ => ().into_any(),
    }
}

// <react-accordion-form-with-icon-sections>
fn react_accordion_form_with_icon_sections() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["personal".to_string()]>
            <AccordionItem value="personal">
                <AccordionTrigger class="justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=USER /></span>
                    "Personal Information"
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="chevron-first">"First name"</FieldLabel>
                            <Input attr:id="chevron-first" attr:r#type="text" attr:placeholder="John" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="chevron-last">"Last name"</FieldLabel>
                            <Input attr:id="chevron-last" attr:r#type="text" attr:placeholder="Doe" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="contact">
                <AccordionTrigger class="justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=MAIL /></span>
                    "Contact Information"
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="chevron-email">"Email"</FieldLabel>
                            <Input attr:id="chevron-email" attr:r#type="email" attr:placeholder="john@example.com" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="chevron-phone">"Phone"</FieldLabel>
                            <Input attr:id="chevron-phone" attr:r#type="tel" attr:placeholder="+1 (555) 000-0000" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="address">
                <AccordionTrigger class="justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=MAP_PIN /></span>
                    "Address Information"
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="chevron-street">"Street"</FieldLabel>
                            <Input attr:id="chevron-street" attr:r#type="text" attr:placeholder="123 Main St" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="chevron-city">"City"</FieldLabel>
                            <Input attr:id="chevron-city" attr:r#type="text" attr:placeholder="New York" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
        </Accordion>
    }
}
// </react-accordion-form-with-icon-sections>

// <react-accordion-form-with-plus-minus-toggle>
fn react_accordion_form_with_plus_minus_toggle() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["personal".to_string()]>
            <AccordionItem value="personal">
                <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=USER /></span>
                    "Personal Information"
                    <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                    <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="plus-end-first">"First name"</FieldLabel>
                            <Input attr:id="plus-end-first" attr:r#type="text" attr:placeholder="John" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="plus-end-last">"Last name"</FieldLabel>
                            <Input attr:id="plus-end-last" attr:r#type="text" attr:placeholder="Doe" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="contact">
                <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=MAIL /></span>
                    "Contact Information"
                    <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                    <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="plus-end-email">"Email"</FieldLabel>
                            <Input attr:id="plus-end-email" attr:r#type="email" attr:placeholder="john@example.com" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="plus-end-phone">"Phone"</FieldLabel>
                            <Input attr:id="plus-end-phone" attr:r#type="tel" attr:placeholder="+1 (555) 000-0000" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="address">
                <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                    <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=MAP_PIN /></span>
                    "Address Information"
                    <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                    <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                </AccordionTrigger>
                <AccordionContent>
                    <FieldGroup class="gap-4 pb-2">
                        <Field>
                            <FieldLabel html_for="plus-end-street">"Street"</FieldLabel>
                            <Input attr:id="plus-end-street" attr:r#type="text" attr:placeholder="123 Main St" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="plus-end-city">"City"</FieldLabel>
                            <Input attr:id="plus-end-city" attr:r#type="text" attr:placeholder="New York" />
                        </Field>
                    </FieldGroup>
                </AccordionContent>
            </AccordionItem>
        </Accordion>
    }
}
// </react-accordion-form-with-plus-minus-toggle>

// <react-accordion-with-category-icons>
fn react_accordion_with_category_icons() -> impl IntoView {
    let items = [
        ("documents", FILE_TEXT, "Documents", "Contracts, briefs and notes shared with your team."),
        ("projects", FOLDER, "Projects", "Everything in flight, with its owner and due date."),
        ("settings", SETTINGS, "Workspace settings", "Plans, invoices, and who can do what."),
        ("team", USERS, "Team members", "Invite people, change roles and remove access."),
    ];
    view! {
        <Accordion class="w-full max-w-md rounded-lg border border-border">
            {items
                .map(|(value, icon, title, body)| view! {
                    <AccordionItem value=value class="border-b px-4 last:border-b-0">
                        <AccordionTrigger class="justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-category-icons>

// <react-accordion-with-icon-subtitle-and-chevron>
fn react_accordion_with_icon_subtitle_and_chevron() -> impl IntoView {
    let items = [
        ("documents", FILE_TEXT, "Documents", "12 files", "Contracts, briefs and notes shared with your team."),
        ("projects", FOLDER, "Projects", "4 active", "Everything in flight, with its owner and due date."),
        ("settings", SETTINGS, "Workspace settings", "Billing and access", "Plans, invoices, and who can do what."),
        ("team", USERS, "Team members", "8 people", "Invite people, change roles and remove access."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["documents".to_string()]>
            {items
                .map(|(value, icon, title, subtitle, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            <span class="flex flex-col gap-0.5">
                                <span>{title}</span>
                                <span class="font-normal text-muted-foreground">{subtitle}</span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-icon-subtitle-and-chevron>

// <react-accordion-with-icons-and-plus-minus-toggle>
fn react_accordion_with_icons_and_plus_minus_toggle() -> impl IntoView {
    let items = [
        ("documents", FILE_TEXT, "Documents", "Contracts, briefs and notes shared with your team."),
        ("projects", FOLDER, "Projects", "Everything in flight, with its owner and due date."),
        ("settings", SETTINGS, "Workspace settings", "Plans, invoices, and who can do what."),
        ("team", USERS, "Team members", "Invite people, change roles and remove access."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["documents".to_string()]>
            {items
                .map(|(value, icon, title, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            {title}
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-icons-and-plus-minus-toggle>

// <react-accordion-with-icons-and-subtitle-text>
fn react_accordion_with_icons_and_subtitle_text() -> impl IntoView {
    let items = [
        ("documents", FILE_TEXT, "Documents", "12 files", "Contracts, briefs and notes shared with your team."),
        ("projects", FOLDER, "Projects", "4 active", "Everything in flight, with its owner and due date."),
        ("settings", SETTINGS, "Workspace settings", "Billing and access", "Plans, invoices, and who can do what."),
        ("team", USERS, "Team members", "8 people", "Invite people, change roles and remove access."),
    ];
    view! {
        <Accordion class="w-full max-w-md">
            {items
                .map(|(value, icon, title, subtitle, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            <span class="flex flex-col gap-0.5">
                                <span>{title}</span>
                                <span class="font-normal text-muted-foreground">{subtitle}</span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-icons-and-subtitle-text>

// <react-accordion-with-left-chevron>
fn react_accordion_with_left_chevron() -> impl IntoView {
    let items = [
        ("ship", "When will my order ship?", "Orders placed before 2 PM ship the same day. Others ship the next working day."),
        ("track", "How do I track my order?", "A tracking link is emailed as soon as the parcel leaves us."),
        ("return", "Can I return an item?", "Yes, within 30 days, unused and in its box. Returns are free."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["ship".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex transition-transform group-aria-expanded/accordion-trigger:rotate-180 [&_svg]:ms-0!"><Icon d=CHEVRON_DOWN /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-left-chevron>

// <react-accordion-with-left-plus-minus-toggle>
fn react_accordion_with_left_plus_minus_toggle() -> impl IntoView {
    let items = [
        ("workspace", "Create your workspace", "Name it after your team or company. You can rename it later."),
        ("invite", "Invite your team", "Add people by email. They get a link that lasts a week."),
        ("project", "Start a project", "Pick a template or begin with an empty board."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["workspace".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex group-aria-expanded/accordion-trigger:hidden [&_svg]:ms-0!"><Icon d=PLUS /></span>
                            <span class="hidden group-aria-expanded/accordion-trigger:flex [&_svg]:ms-0!"><Icon d=MINUS /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-left-plus-minus-toggle>

// <react-accordion-with-plus-minus-toggle>
fn react_accordion_with_plus_minus_toggle() -> impl IntoView {
    let items = [
        ("methods", "Which payment methods do you accept?", "All major cards, and bank transfer on annual plans."),
        ("change", "Can I change plans later?", "Yes. Upgrades apply at once; downgrades at the end of the cycle."),
        ("refund", "Do you offer refunds?", "Within 14 days of a charge, no questions asked."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["methods".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden!">
                            {title}
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-plus-minus-toggle>

// <react-accordion-with-subtitle-and-plus-minus-toggle>
fn react_accordion_with_subtitle_and_plus_minus_toggle() -> impl IntoView {
    let items = [
        ("start", "Getting started", "Set up in five minutes", "Create a workspace, invite your team and make your first project."),
        ("billing", "Billing", "Plans, invoices and receipts", "Change your plan at any time. Invoices are emailed on the first of the month."),
        ("security", "Security", "Sign-in and permissions", "Turn on two-factor sign-in and choose what each role can see."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["start".to_string()]>
            {items
                .map(|(value, title, subtitle, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden!">
                            <span class="flex flex-col gap-0.5">
                                <span>{title}</span>
                                <span class="font-normal text-muted-foreground">{subtitle}</span>
                            </span>
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-subtitle-and-plus-minus-toggle>

// <react-accordion-with-subtitle-text>
fn react_accordion_with_subtitle_text() -> impl IntoView {
    let items = [
        ("start", "Getting started", "Set up in five minutes", "Create a workspace, invite your team and make your first project."),
        ("billing", "Billing", "Plans, invoices and receipts", "Change your plan at any time. Invoices are emailed on the first of the month."),
        ("security", "Security", "Sign-in and permissions", "Turn on two-factor sign-in and choose what each role can see."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["start".to_string()]>
            {items
                .map(|(value, title, subtitle, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger>
                            <span class="flex flex-col gap-0.5">
                                <span>{title}</span>
                                <span class="font-normal text-muted-foreground">{subtitle}</span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-accordion-with-subtitle-text>

// <react-full-featured-accordion>
fn react_full_featured_accordion() -> impl IntoView {
    let items = [
        ("documents", FILE_TEXT, "Documents", "12 files", "Contracts, briefs and notes shared with your team."),
        ("projects", FOLDER, "Projects", "4 active", "Everything in flight, with its owner and due date."),
        ("settings", SETTINGS, "Workspace settings", "Billing and access", "Plans, invoices, and who can do what."),
        ("team", USERS, "Team members", "8 people", "Invite people, change roles and remove access."),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["documents".to_string()]>
            {items
                .map(|(value, icon, title, subtitle, body)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            <span class="flex flex-col gap-0.5">
                                <span>{title}</span>
                                <span class="font-normal text-muted-foreground">{subtitle}</span>
                            </span>
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-full-featured-accordion>

// <react-multi-level-accordion-with-icons>
fn react_multi_level_accordion_with_icons() -> impl IntoView {
    let topics = [
        ("account", FILE_TEXT, "Documents", [("share", "Sharing a document", "Invite by email or copy a link."), ("history", "Version history", "Every save is kept for 90 days.")]),
        ("projects", FOLDER, "Projects", [("create", "Creating a project", "Start from a template or from nothing."), ("archive", "Archiving a project", "Archived projects are read-only and can be restored.")]),
        ("team", USERS, "Team members", [("invite", "Inviting people", "Add them by email, one or many."), ("roles", "Changing roles", "Admins can change anyone's role but the owner's.")]),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["account".to_string()]>
            {topics
                .map(|(value, icon, title, articles)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="justify-start gap-3">
                            <span class="flex text-muted-foreground [&_svg]:ms-0!"><Icon d=icon /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>
                            <Accordion class="ps-4">
                                {articles
                                    .map(|(value, title, body)| view! {
                                        <AccordionItem value=value>
                                            <AccordionTrigger>{title}</AccordionTrigger>
                                            <AccordionContent>{body}</AccordionContent>
                                        </AccordionItem>
                                    })
                                    .collect_view()}
                            </Accordion>
                        </AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-multi-level-accordion-with-icons>

// <react-multi-level-accordion-with-left-plus-trigger>
fn react_multi_level_accordion_with_left_plus_trigger() -> impl IntoView {
    let topics = [
        ("account", "Account", [("profile", "Editing your profile", "Change your name and photo from Settings."), ("email", "Changing your email", "Enter the new address and confirm it from the link we send.")]),
        ("billing", "Billing", [("plans", "Choosing a plan", "Compare what each plan includes on the pricing page."), ("invoices", "Finding invoices", "Every invoice is listed under Billing, newest first.")]),
        ("security", "Security", [("2fa", "Two-factor sign-in", "Add an authenticator app under Security."), ("sessions", "Signing out everywhere", "End every other session with one button.")]),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["account".to_string()]>
            {topics
                .map(|(value, title, articles)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex group-aria-expanded/accordion-trigger:hidden [&_svg]:ms-0!"><Icon d=PLUS /></span>
                            <span class="hidden group-aria-expanded/accordion-trigger:flex [&_svg]:ms-0!"><Icon d=MINUS /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>
                            <Accordion class="ps-4">
                                {articles
                                    .map(|(value, title, body)| view! {
                                        <AccordionItem value=value>
                                            <AccordionTrigger>{title}</AccordionTrigger>
                                            <AccordionContent>{body}</AccordionContent>
                                        </AccordionItem>
                                    })
                                    .collect_view()}
                            </Accordion>
                        </AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-multi-level-accordion-with-left-plus-trigger>

// <react-multi-level-accordion-with-plus-minus-trigger>
fn react_multi_level_accordion_with_plus_minus_trigger() -> impl IntoView {
    let topics = [
        ("account", "Account", [("profile", "Editing your profile", "Change your name and photo from Settings."), ("email", "Changing your email", "Enter the new address and confirm it from the link we send.")]),
        ("billing", "Billing", [("plans", "Choosing a plan", "Compare what each plan includes on the pricing page."), ("invoices", "Finding invoices", "Every invoice is listed under Billing, newest first.")]),
        ("security", "Security", [("2fa", "Two-factor sign-in", "Add an authenticator app under Security."), ("sessions", "Signing out everywhere", "End every other session with one button.")]),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["account".to_string()]>
            {topics
                .map(|(value, title, articles)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden!">
                            {title}
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>
                            <Accordion class="ps-4">
                                {articles
                                    .map(|(value, title, body)| view! {
                                        <AccordionItem value=value>
                                            <AccordionTrigger>{title}</AccordionTrigger>
                                            <AccordionContent>{body}</AccordionContent>
                                        </AccordionItem>
                                    })
                                    .collect_view()}
                            </Accordion>
                        </AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-multi-level-accordion-with-plus-minus-trigger>

// <react-multi-level-nested-accordion-component>
fn react_multi_level_nested_accordion_component() -> impl IntoView {
    let topics = [
        ("account", "Account", [("profile", "Editing your profile", "Change your name and photo from Settings."), ("email", "Changing your email", "Enter the new address and confirm it from the link we send.")]),
        ("billing", "Billing", [("plans", "Choosing a plan", "Compare what each plan includes on the pricing page."), ("invoices", "Finding invoices", "Every invoice is listed under Billing, newest first.")]),
        ("security", "Security", [("2fa", "Two-factor sign-in", "Add an authenticator app under Security."), ("sessions", "Signing out everywhere", "End every other session with one button.")]),
    ];
    view! {
        <Accordion class="w-full max-w-md" default_value=vec!["account".to_string()]>
            {topics
                .map(|(value, title, articles)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>
                            <Accordion class="ps-4">
                                {articles
                                    .map(|(value, title, body)| view! {
                                        <AccordionItem value=value>
                                            <AccordionTrigger>{title}</AccordionTrigger>
                                            <AccordionContent>{body}</AccordionContent>
                                        </AccordionItem>
                                    })
                                    .collect_view()}
                            </Accordion>
                        </AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-multi-level-nested-accordion-component>

// <react-standard-accordion-with-chevron>
fn react_standard_accordion_with_chevron() -> impl IntoView {
    let items = [
        ("trial", "How does the free trial work?", "You get every feature for 14 days. No card is needed to start."),
        ("after", "What happens after the trial?", "You choose a plan, or your workspace becomes read-only."),
        ("extend", "Can I extend the trial?", "Write to us and we'll add a week."),
    ];
    view! {
        <Accordion class="w-full max-w-md rounded-lg border border-border" default_value=vec!["trial".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value class="border-b px-4 last:border-b-0">
                        <AccordionTrigger>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-standard-accordion-with-chevron>

// <react-tab-style-accordion-component>
fn react_tab_style_accordion_component() -> impl IntoView {
    let items = [
        ("email", "How do I change my email?", "Open Settings, then Account, and enter the new address. We'll send a link to confirm it."),
        ("password", "How do I reset my password?", "Use Forgot password on the sign-in page."),
        ("delete", "How do I delete my account?", "Settings, then Account, then Delete. This can't be undone."),
    ];
    view! {
        <Accordion class="flex w-full max-w-md flex-col gap-2" default_value=vec!["email".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value class="rounded-lg border border-border px-4">
                        <AccordionTrigger>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-tab-style-accordion-component>

// <react-tab-style-accordion-with-left-chevron>
fn react_tab_style_accordion_with_left_chevron() -> impl IntoView {
    let items = [
        ("sso", "Do you support single sign-on?", "Yes, with SAML and OpenID Connect, on the Enterprise plan."),
        ("2fa", "Is two-factor sign-in available?", "On every plan, with an authenticator app or a security key."),
        ("data", "Where is my data stored?", "In the region you choose when you create your workspace."),
    ];
    view! {
        <Accordion class="flex w-full max-w-md flex-col gap-2" default_value=vec!["sso".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value class="rounded-lg border border-border px-4">
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex transition-transform group-aria-expanded/accordion-trigger:rotate-180 [&_svg]:ms-0!"><Icon d=CHEVRON_DOWN /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-tab-style-accordion-with-left-chevron>

// <react-tab-style-accordion-with-left-plus-trigger>
fn react_tab_style_accordion_with_left_plus_trigger() -> impl IntoView {
    let items = [
        ("slack", "Does it work with Slack?", "Yes. Updates post to the channels you choose."),
        ("api", "Is there an API?", "Everything the app does is available over a REST API."),
        ("webhooks", "Do you send webhooks?", "For every event, with retries and a signing secret."),
    ];
    view! {
        <Accordion class="flex w-full max-w-md flex-col gap-2" default_value=vec!["slack".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value class="rounded-lg border border-border px-4">
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden! justify-start gap-3">
                            <span class="flex group-aria-expanded/accordion-trigger:hidden [&_svg]:ms-0!"><Icon d=PLUS /></span>
                            <span class="hidden group-aria-expanded/accordion-trigger:flex [&_svg]:ms-0!"><Icon d=MINUS /></span>
                            {title}
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-tab-style-accordion-with-left-plus-trigger>

// <react-tab-style-accordion-with-plus-trigger>
fn react_tab_style_accordion_with_plus_trigger() -> impl IntoView {
    let items = [
        ("seats", "How many people can I add?", "As many as your plan has seats. Guests are free."),
        ("roles", "What roles are there?", "Owner, admin, member and guest, each with its own permissions."),
        ("transfer", "Can I transfer ownership?", "Yes, from the team page, to any admin."),
    ];
    view! {
        <Accordion class="flex w-full max-w-md flex-col gap-2" default_value=vec!["seats".to_string()]>
            {items
                .map(|(value, title, body)| view! {
                    <AccordionItem value=value class="rounded-lg border border-border px-4">
                        <AccordionTrigger class="[&>span:nth-last-child(-n+2)]:hidden!">
                            {title}
                            <span class="ms-auto flex group-aria-expanded/accordion-trigger:hidden"><Icon d=PLUS /></span>
                            <span class="ms-auto hidden group-aria-expanded/accordion-trigger:flex"><Icon d=MINUS /></span>
                        </AccordionTrigger>
                        <AccordionContent>{body}</AccordionContent>
                    </AccordionItem>
                })
                .collect_view()}
        </Accordion>
    }
}
// </react-tab-style-accordion-with-plus-trigger>
