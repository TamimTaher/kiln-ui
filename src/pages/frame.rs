use crate::site::Doc;
use crate::ui::button::Button;
use crate::ui::field::*;
use crate::ui::frame::*;
use crate::ui::input::Input;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "frame",
    group: "Layout",
    title: "Frame",
    icon: crate::icons::NAV_FRAME,
    summary: "A tinted shell that groups bordered panels under one header, with a footer below, for settings sections and dashboards.",
    intro: "A frame is a tinted shell around one section of a page: a header with a title and a line of description, one or more bordered panels on the page background, and an optional footer under them. Use it for a settings section or a dashboard block that holds more than one surface, such as a plan summary above the payment method. For one subject with a single body, a Card is the smaller choice. For a list of similar rows, use Item.",
    file: "src/ui/frame.rs",
    source: include_str!("../ui/frame.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::frame::*;

view! {
    <Frame>
        <FrameHeader>
            <FrameTitle>"Section header"</FrameTitle>
            <FrameDescription>"Brief description about the section"</FrameDescription>
        </FrameHeader>
        <FramePanel>"..."</FramePanel>
        <FrameFooter>"..."</FrameFooter>
    </Frame>
}"#,
    a11y: "A frame takes no focus and has no keys. Frame renders a section, so the header of FrameHeader and the footer of FrameFooter belong to the frame and never become the page's banner or contentinfo landmarks. The section has no name, so it adds no landmark of its own. FrameTitle renders an h2, which puts the frame in the heading outline. Use your own heading element in FrameHeader when the frame sits under an h2 of its own.",
    keys: &[],
    demos: &[
        ("separated_panels", "Separated panels", "Two panels under one header and no footer, each holding a short heading and a line of text. The second panel gets a 4px gap from a rule on Frame that spaces any panel following another, so the stack needs no margins of its own. Use separate panels when one section has two surfaces that shouldn't share a body, like a plan summary and the payment method under it."),
        ("billing", "Billing form", "The billing section of a settings page: the invoice email in one panel, the company name and tax ID in a second, and a Save button in FrameFooter. A form wraps the whole Frame, so that one button submits the fields of both panels, and a line beside it confirms the save. Use this layout when one settings section holds more than one group of fields."),
    ],
    demo_source: include_str!("frame.rs"),
    render,
    api: &[
        ("Frame", &[("class", "String", "\"\"", "Extra classes.")]),
        ("FramePanel", &[("class", "String", "\"\"", "Extra classes.")]),
        ("FrameHeader", &[("class", "String", "\"\"", "Extra classes.")]),
        ("FrameTitle", &[("class", "String", "\"\"", "Extra classes.")]),
        ("FrameDescription", &[("class", "String", "\"\"", "Extra classes.")]),
        ("FrameFooter", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, separated_panels, billing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-md">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Brief description about the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h3 class="text-sm font-semibold">"Section title"</h3>
                <p class="text-sm text-muted-foreground">"Section description"</p>
            </FramePanel>
            <FrameFooter>
                <p class="text-sm text-muted-foreground">"Footer"</p>
            </FrameFooter>
        </Frame>
    }
}
// </hero>

// <separated_panels>
fn separated_panels() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-md">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Brief description about the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h3 class="text-sm font-semibold">"Separated panel"</h3>
                <p class="text-sm text-muted-foreground">"Section description"</p>
            </FramePanel>
            <FramePanel>
                <h3 class="text-sm font-semibold">"Separated panel"</h3>
                <p class="text-sm text-muted-foreground">"Section description"</p>
            </FramePanel>
        </Frame>
    }
}
// </separated_panels>

// <billing>
fn billing() -> impl IntoView {
    let saved = RwSignal::new(false);
    view! {
        // The demo keeps the values on the page instead of sending them anywhere.
        <form
            class="w-full max-w-md"
            on:input=move |_| saved.set(false)
            on:submit=move |ev| {
                ev.prevent_default();
                saved.set(true);
            }
        >
            <Frame>
                <FrameHeader>
                    <FrameTitle>"Billing"</FrameTitle>
                    <FrameDescription>"Where invoices go and what they show."</FrameDescription>
                </FrameHeader>
                <FramePanel class="flex flex-col gap-4">
                    <h3 class="text-sm font-semibold">"Recipient"</h3>
                    <Field>
                        <FieldLabel html_for="frame-billing-email">"Invoice email"</FieldLabel>
                        <Input attr:id="frame-billing-email" attr:name="invoiceEmail" attr:required=true attr:r#type="email" attr:value="billing@acme.com" />
                        <FieldDescription>"Each invoice is sent here as a PDF."</FieldDescription>
                    </Field>
                </FramePanel>
                <FramePanel class="flex flex-col gap-4">
                    <h3 class="text-sm font-semibold">"Company"</h3>
                    <FieldGroup>
                        <Field>
                            <FieldLabel html_for="frame-billing-company">"Company name"</FieldLabel>
                            <Input attr:id="frame-billing-company" attr:name="companyName" attr:required=true attr:r#type="text" attr:value="Acme Inc." />
                        </Field>
                        <Field>
                            <FieldLabel html_for="frame-billing-tax-id">"Tax ID"</FieldLabel>
                            <Input attr:id="frame-billing-tax-id" attr:name="taxId" attr:placeholder="EU123456789" attr:r#type="text" />
                            <FieldDescription>"Printed on every invoice, under the company name."</FieldDescription>
                        </Field>
                    </FieldGroup>
                </FramePanel>
                <FrameFooter class="flex items-center justify-end gap-3">
                    <p class="text-sm text-muted-foreground" role="status">{move || if saved.get() { "Changes saved" } else { "" }}</p>
                    <Button attr:r#type="submit">"Save"</Button>
                </FrameFooter>
            </Frame>
        </form>
    }
}
// </billing>
