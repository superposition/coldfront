use topcoat::{
    Result,
    view::{component, view},
};

use crate::{
    atoms::{ActionTone, action_link, eyebrow, signal_chip, wordmark},
    molecules::{dispatch_item, signal_card},
};

#[component]
pub async fn command_header() -> Result {
    view! {
        <header class="cf-command-header">
            <a href="/" class="cf-command-header__brand">wordmark()</a>
            <nav class="cf-command-header__nav" aria-label="Primary navigation">
                <a href="#signal">"Signal"</a>
                <a href="#briefing">"Briefing"</a>
                <a href="#contact">"Contact"</a>
            </nav>
            signal_chip(label: "Transmission open")
        </header>
    }
}

#[component]
pub async fn hero_transmission() -> Result {
    view! {
        <section class="cf-hero" id="signal">
            <div class="cf-hero__main">
                eyebrow(label: "Field transmission 001")
                <h1 class="cf-hero__title">
                    <span>"COLD"</span>
                    <span class="cf-hero__title-ice">"FRONT"</span>
                </h1>
                <div class="cf-hero__statement">
                    <p>
                        "The storm has a memory."
                        <br>
                        "An original game in development."
                    </p>
                    <div class="cf-hero__actions">
                        action_link(href: "#briefing", label: "Enter the briefing")
                        action_link(
                            href: "#contact",
                            label: "Track the signal",
                            tone: ActionTone::Quiet,
                        )
                    </div>
                </div>
            </div>
            <aside class="cf-hero__rail" aria-label="Field conditions">
                <p class="cf-hero__rail-label">"CURRENT CONDITIONS"</p>
                signal_card(
                    code: "N–71",
                    label: "Visibility",
                    value: "04%",
                    detail: "Whiteout protocol remains in effect.",
                )
                signal_card(
                    code: "B–09",
                    label: "Signal",
                    value: "WEAK",
                    detail: "One carrier is still moving north.",
                )
                <p class="cf-hero__coordinates">"71°10′N / 08°42′W"</p>
            </aside>
        </section>
    }
}

#[component]
pub async fn briefing_grid() -> Result {
    view! {
        <section class="cf-briefing" id="briefing">
            <div class="cf-briefing__heading">
                eyebrow(label: "Briefing archive")
                <h2>"What survives the weather becomes the story."</h2>
            </div>
            <div class="cf-briefing__items">
                dispatch_item(
                    code: "01 / WORLD",
                    title: "The front is moving",
                    summary: "The first field notes will define the place, the pressure, and what the player is fighting to preserve.",
                )
                dispatch_item(
                    code: "02 / SYSTEMS",
                    title: "Rules before promises",
                    summary: "Gameplay, platform, and release details will appear here only after they are real.",
                )
                dispatch_item(
                    code: "03 / DISPATCH",
                    title: "Keep the channel open",
                    summary: "This archive is ready to grow into development notes, playtest calls, and world transmissions.",
                )
            </div>
        </section>
    }
}

#[component]
pub async fn field_footer() -> Result {
    view! {
        <footer class="cf-field-footer" id="contact">
            <div>
                eyebrow(label: "End transmission")
                <p class="cf-field-footer__call">"Stay close to the signal."</p>
            </div>
            <div class="cf-field-footer__meta">
                wordmark()
                <p>"Original game / In development"</p>
                <p>"Cold Front © 2026"</p>
            </div>
        </footer>
    }
}

#[component]
pub async fn landing_shell() -> Result {
    view! {
        <main class="cf-shell">
            command_header()
            hero_transmission()
            briefing_grid()
            field_footer()
        </main>
    }
}
