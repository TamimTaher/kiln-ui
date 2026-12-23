//! Empty State blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, EXTERNAL_LINK, FOLDER_PLUS, KEY, LINK, PLUS, USERS};
use crate::ui::button::{Button, Variant};
use crate::ui::input::Input;
use crate::ui::kbd::Kbd;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "empty-state",
    title: "Empty State",
    summary: "What a screen shows before there is anything on it, and the one thing to do about that.",
    examples: &[
        ("empty-state-first-project", "First Project Empty State", "First run", "A first-run screen for a workspace with no projects: what a project is, and two ways to make one."),
        ("empty-state-invite-team", "Invite Team Empty State", "First run", "A screen for a team of one: a field to invite people by email, and a link to share instead."),
        ("empty-state-no-api-keys", "No API Keys Empty State", "Developer tools", "A screen for a project with no API keys: what a key is for, a button to make one, and where the docs are."),
    ],
    source: include_str!("empty_state.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "empty-state-first-project" => empty_state_first_project().into_any(),
        "empty-state-invite-team" => empty_state_invite_team().into_any(),
        "empty-state-no-api-keys" => empty_state_no_api_keys().into_any(),
        _ => ().into_any(),
    }
}

// <empty-state-first-project>
fn empty_state_first_project() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex max-w-md flex-col items-center rounded-xl border border-dashed border-border px-6 py-12 text-center">
                <span class="flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=FOLDER_PLUS /></span>
                <h2 class="mt-4 text-lg font-semibold tracking-tight">"Create your first project"</h2>
                <p class="mt-1 text-pretty text-sm text-muted-foreground">"A project is one thing you ship: an app, a site, a service. It takes a minute."</p>
                <div class="mt-5 flex flex-wrap justify-center gap-2"><Button><Icon d=PLUS />"New project"</Button><Button variant=Variant::Outline>"Import from Git"</Button></div>
                <p class="mt-4 text-xs text-muted-foreground">"Or press "<Kbd>"N"</Kbd>" anywhere."</p>
            </div>
        </section>
    }
}
// </empty-state-first-project>

// <empty-state-invite-team>
fn empty_state_invite_team() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex max-w-md flex-col items-center rounded-xl border border-dashed border-border px-6 py-12 text-center">
                <span class="flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=USERS /></span>
                <h2 class="mt-4 text-lg font-semibold tracking-tight">"It is quiet in here"</h2>
                <p class="mt-1 text-pretty text-sm text-muted-foreground">"Releases go better with a second pair of eyes. Invite the people you ship with."</p>
                <div class="mt-5 flex flex-wrap justify-center gap-2"></div>
                <form class="mt-1 flex w-full gap-2" on:submit=|ev| ev.prevent_default()>
                    <Input attr:r#type="email" attr:placeholder="teammate@company.com" attr:aria-label="Email to invite" />
                    <Button attr:r#type="submit">"Invite"</Button>
                </form>
                <button type="button" class="mt-3 flex cursor-pointer items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground [&_svg]:size-3.5"><Icon d=LINK />"Copy an invite link instead"</button>
            </div>
        </section>
    }
}
// </empty-state-invite-team>

// <empty-state-no-api-keys>
fn empty_state_no_api_keys() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex max-w-md flex-col items-center rounded-xl border border-dashed border-border px-6 py-12 text-center">
                <span class="flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=KEY /></span>
                <h2 class="mt-4 text-lg font-semibold tracking-tight">"No API keys yet"</h2>
                <p class="mt-1 text-pretty text-sm text-muted-foreground">"A key lets your build server deploy without signing in. Make one per machine."</p>
                <div class="mt-5 flex flex-wrap justify-center gap-2"><Button><Icon d=PLUS />"Create a key"</Button><Button variant=Variant::Ghost>"Read the docs"<Icon d=EXTERNAL_LINK /></Button></div>
                <pre class="mt-5 w-full overflow-x-auto rounded-lg bg-muted p-3 text-left font-mono text-xs"><code>"acme deploy --key $ACME_API_KEY"</code></pre>
            </div>
        </section>
    }
}
// </empty-state-no-api-keys>
