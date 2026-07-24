use topcoat::{
    Result,
    view::{component, view},
};

#[component]
pub async fn wordmark() -> Result {
    view! {
        <span class="cf-wordmark" aria-label="Cold Front">
            <span class="cf-wordmark__glyph" aria-hidden="true">
                <i></i>
                <i></i>
            </span>
            <span class="cf-wordmark__text">"COLD FRONT"</span>
        </span>
    }
}

#[component]
pub async fn eyebrow(#[into] label: String) -> Result {
    view! {
        <p class="cf-eyebrow">
            <span aria-hidden="true">"//"</span>
            (label)
        </p>
    }
}

#[component]
pub async fn signal_chip(#[into] label: String) -> Result {
    view! {
        <span class="cf-signal-chip">
            <span class="cf-signal-chip__dot" aria-hidden="true"></span>
            (label)
        </span>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionTone {
    #[default]
    Primary,
    Quiet,
}

#[component]
pub async fn action_link(
    #[into] href: String,
    #[into] label: String,
    #[default] tone: ActionTone,
) -> Result {
    let class_name = match tone {
        ActionTone::Primary => "cf-action cf-action--primary",
        ActionTone::Quiet => "cf-action cf-action--quiet",
    };

    view! {
        <a class=(class_name) href=(href)>
            <span>(label)</span>
            <span aria-hidden="true">"↗"</span>
        </a>
    }
}
