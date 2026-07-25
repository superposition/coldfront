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
                        "The world went white."
                        <br>
                        "You and the dog kept moving."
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
                    label: "Companion",
                    value: "CLOSE",
                    detail: "His tracks are still beside yours.",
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
                <h2>"A man. His dog. The last warm trail north."</h2>
            </div>
            <div class="cf-briefing__items">
                dispatch_item(
                    code: "01 / WORLD",
                    title: "The front is moving",
                    summary: "Every mile erases the road behind you. Shelter, warmth, and the next safe crossing are never guaranteed.",
                )
                dispatch_item(
                    code: "02 / COMPANION",
                    title: "Trust is the survival system",
                    summary: "Read his posture, share what you carry, and earn the decisions that keep both of you alive.",
                )
                dispatch_item(
                    code: "03 / DISPATCH",
                    title: "Keep the channel open",
                    summary: "Field reports, playtest calls, and transmissions will chart the route as the game takes shape.",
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
                <p class="cf-field-footer__call">"Bring him home."</p>
            </div>
            <div class="cf-field-footer__meta">
                wordmark()
                <p>"Companion survival story / In development"</p>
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
