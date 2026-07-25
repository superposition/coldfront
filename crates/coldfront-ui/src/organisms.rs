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
            <a href="./" class="cf-command-header__brand">wordmark()</a>
            <nav class="cf-command-header__nav" aria-label="Primary navigation">
                <a href="#signal">"Mission"</a>
                <a href="#briefing">"Intel"</a>
                <a href="#contact">"Dead drop"</a>
            </nav>
            signal_chip(label: "Secure channel live")
        </header>
    }
}

#[component]
pub async fn hero_transmission() -> Result {
    view! {
        <section class="cf-hero" id="signal">
            <div class="cf-hero__main">
                eyebrow(label: "Eyes only / Operation Cold Front")
                <h1 class="cf-hero__title">
                    <span>"COLD"</span>
                    <span class="cf-hero__title-ice">"FRONT"</span>
                </h1>
                <div class="cf-hero__statement">
                    <p>
                        "Your cover is blown."
                        <br>
                        "The intercept contains the extraction route."
                    </p>
                    <div class="cf-hero__actions">
                        action_link(href: "#briefing", label: "Open mission dossier")
                        action_link(
                            href: "#contact",
                            label: "Trace the dead drop",
                            tone: ActionTone::Quiet,
                        )
                    </div>
                </div>
            </div>
            <aside class="cf-hero__rail" aria-label="Live intelligence">
                <p class="cf-hero__rail-label">"LIVE INTELLIGENCE"</p>
                signal_card(
                    code: "N–71",
                    label: "Satellite cover",
                    value: "04%",
                    detail: "The whiteout is hiding you from orbital surveillance.",
                )
                signal_card(
                    code: "B–09",
                    label: "One-time cipher",
                    value: "VALID",
                    detail: "Use it once. The Directorate will burn it on contact.",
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
                eyebrow(label: "Declassified mission dossier")
                <h2>"One burned agent. One compromised channel. Seventy-two hours to stop the handoff."</h2>
            </div>
            <div class="cf-briefing__items">
                dispatch_item(
                    code: "01 / OBJECTIVE",
                    title: "Intercept the courier",
                    summary: "A dead station transmitted one final coordinate. Reach the exchange before the Directorate erases the evidence.",
                )
                dispatch_item(
                    code: "02 / COUNTERINTEL",
                    title: "Trust nobody on the channel",
                    summary: "Every voice may be compromised. Verify the code phrase before you follow an order.",
                )
                dispatch_item(
                    code: "03 / EXTRACTION",
                    title: "Cross before the sky clears",
                    summary: "The storm is your cover. When the satellites return, every road north becomes a kill zone.",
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
                eyebrow(label: "Final directive")
                <p class="cf-field-footer__call">"Break the handoff. Burn the channel. Disappear."</p>
            </div>
            <div class="cf-field-footer__meta">
                wordmark()
                <p>"Fictional espionage game / In development"</p>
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
