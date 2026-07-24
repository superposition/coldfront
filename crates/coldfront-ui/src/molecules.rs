use topcoat::{
    Result,
    view::{component, view},
};

use crate::atoms::eyebrow;

#[component]
pub async fn signal_card(
    #[into] code: String,
    #[into] label: String,
    #[into] value: String,
    #[into] detail: String,
) -> Result {
    view! {
        <article class="cf-signal-card">
            <div class="cf-signal-card__top">
                eyebrow(label: label)
                <span class="cf-signal-card__code">(code)</span>
            </div>
            <strong class="cf-signal-card__value">(value)</strong>
            <p class="cf-signal-card__detail">(detail)</p>
        </article>
    }
}

#[component]
pub async fn dispatch_item(
    #[into] code: String,
    #[into] title: String,
    #[into] summary: String,
) -> Result {
    view! {
        <article class="cf-dispatch-item">
            <p class="cf-dispatch-item__code">(code)</p>
            <div>
                <h3>(title)</h3>
                <p>(summary)</p>
            </div>
            <span class="cf-dispatch-item__arrow" aria-hidden="true">"↗"</span>
        </article>
    }
}
