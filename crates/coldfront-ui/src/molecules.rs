use topcoat::{
    Result,
    view::{Attributes, component, view},
};

use crate::atoms::{StatusTone, VitalState, eyebrow, status_badge, vital_meter};

/// High-level state of the player's companion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompanionState {
    /// The companion is calm and responsive.
    #[default]
    Steady,
    /// The companion has noticed a threat or route change.
    Alert,
    /// The companion needs immediate help.
    Distressed,
}

impl CompanionState {
    /// Returns the stable value rendered to `data-state`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Steady => "steady",
            Self::Alert => "alert",
            Self::Distressed => "distressed",
        }
    }

    /// Returns the short label rendered on the card.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Steady => "Steady",
            Self::Alert => "Alert",
            Self::Distressed => "Distressed",
        }
    }

    /// Returns the semantic tone for this state.
    #[must_use]
    pub const fn tone(self) -> StatusTone {
        match self {
            Self::Steady => StatusTone::Positive,
            Self::Alert => StatusTone::Caution,
            Self::Distressed => StatusTone::Critical,
        }
    }
}

/// Readiness of a carried survival resource.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceState {
    /// The resource has sufficient capacity.
    #[default]
    Ready,
    /// The resource should be conserved.
    Low,
    /// The resource is nearly exhausted.
    Critical,
    /// No usable capacity remains.
    Depleted,
}

impl ResourceState {
    /// Returns the stable value rendered to `data-state`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Low => "low",
            Self::Critical => "critical",
            Self::Depleted => "depleted",
        }
    }

    /// Returns the short label rendered on the card.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Low => "Low",
            Self::Critical => "Critical",
            Self::Depleted => "Depleted",
        }
    }

    /// Returns the semantic tone for this state.
    #[must_use]
    pub const fn tone(self) -> StatusTone {
        match self {
            Self::Ready => StatusTone::Positive,
            Self::Low => StatusTone::Caution,
            Self::Critical | Self::Depleted => StatusTone::Critical,
        }
    }
}

/// Visual and semantic state of an interactive decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecisionState {
    /// The decision can be selected.
    #[default]
    Available,
    /// The parent currently owns this as the selected decision.
    Selected,
    /// The decision cannot currently be selected.
    Unavailable,
}

impl DecisionState {
    /// Returns the stable value rendered to `data-state`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Selected => "selected",
            Self::Unavailable => "unavailable",
        }
    }

    /// Returns the value for the button's `aria-pressed` state.
    #[must_use]
    pub const fn is_selected(self) -> bool {
        matches!(self, Self::Selected)
    }

    /// Returns whether native button interaction must be disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        matches!(self, Self::Unavailable)
    }
}

/// Threat level associated with a route.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteRisk {
    /// The route has no known immediate threat.
    #[default]
    Low,
    /// The route has a known exposure or supply cost.
    Elevated,
    /// The route carries a likely critical consequence.
    Severe,
}

impl RouteRisk {
    /// Returns the short label rendered on a route option.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low risk",
            Self::Elevated => "Elevated risk",
            Self::Severe => "Severe risk",
        }
    }

    /// Returns the semantic tone for the risk.
    #[must_use]
    pub const fn tone(self) -> StatusTone {
        match self {
            Self::Low => StatusTone::Positive,
            Self::Elevated => StatusTone::Caution,
            Self::Severe => StatusTone::Critical,
        }
    }
}

/// Content rendered by [`decision_card`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionCard {
    /// Stable DOM id for the button and its description.
    pub id: String,
    /// Short operational code displayed in the header.
    pub code: String,
    /// Primary decision label.
    pub title: String,
    /// Consequence or route explanation.
    pub summary: String,
    /// Status badge label.
    pub meta_label: String,
    /// Supporting value displayed in the footer.
    pub meta_value: String,
}

impl DecisionCard {
    /// Creates content for a generic decision card.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        code: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
        meta_label: impl Into<String>,
        meta_value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            title: title.into(),
            summary: summary.into(),
            meta_label: meta_label.into(),
            meta_value: meta_value.into(),
        }
    }
}

/// Content rendered by [`route_option`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteOption {
    /// Stable DOM id for the button and its description.
    pub id: String,
    /// Bearing or directional code.
    pub bearing: String,
    /// Primary route label.
    pub title: String,
    /// Route consequence or terrain explanation.
    pub summary: String,
    /// Human-readable route distance.
    pub distance: String,
    /// Threat level associated with the route.
    pub risk: RouteRisk,
}

impl RouteOption {
    /// Creates content for a route-specific decision.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        bearing: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
        distance: impl Into<String>,
        risk: RouteRisk,
    ) -> Self {
        Self {
            id: id.into(),
            bearing: bearing.into(),
            title: title.into(),
            summary: summary.into(),
            distance: distance.into(),
            risk,
        }
    }
}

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

/// Informational readout for companion condition and trust.
#[component]
pub async fn companion_card(
    #[into] name: String,
    #[into] call_sign: String,
    #[into] detail: String,
    condition: u8,
    trust: u8,
    #[default] state: CompanionState,
) -> Result {
    view! {
        <article class="cf-info-card cf-companion-card" data-state=(state.as_str())>
            <header class="cf-info-card__header">
                eyebrow(label: call_sign)
                status_badge(label: state.label(), tone: state.tone())
            </header>
            <div class="cf-info-card__body">
                <h3>(name)</h3>
                <p>(detail)</p>
            </div>
            <div class="cf-info-card__vitals">
                vital_meter(
                    label: "Condition",
                    value: condition,
                    state: VitalState::from_percent(condition),
                )
                vital_meter(
                    label: "Trust",
                    value: trust,
                    state: VitalState::from_percent(trust),
                )
            </div>
        </article>
    }
}

/// Informational readout for one carried survival resource.
#[component]
pub async fn resource_card(
    #[into] code: String,
    #[into] label: String,
    #[into] amount: String,
    #[into] detail: String,
    reserve: u8,
    #[default] state: ResourceState,
) -> Result {
    view! {
        <article class="cf-info-card cf-resource-card" data-state=(state.as_str())>
            <header class="cf-info-card__header">
                eyebrow(label: code)
                status_badge(label: state.label(), tone: state.tone())
            </header>
            <div class="cf-info-card__body cf-resource-card__body">
                <div>
                    <h3>(label)</h3>
                    <p>(detail)</p>
                </div>
                <strong class="cf-resource-card__amount">(amount)</strong>
            </div>
            vital_meter(
                label: "Reserve",
                value: reserve,
                state: VitalState::from_percent(reserve),
            )
        </article>
    }
}

/// Generic pressable decision card.
///
/// `attrs` is intentionally forwarded to the native button. A parent can own
/// Topcoat signals and pass `@click`, `:aria-pressed`, and `:data-state`
/// bindings without the card creating local state.
#[component]
pub async fn decision_card(
    card: DecisionCard,
    #[default] tone: StatusTone,
    #[default] state: DecisionState,
    #[default] attrs: Attributes,
) -> Result {
    let DecisionCard {
        id,
        code,
        title,
        summary,
        meta_label,
        meta_value,
    } = card;
    let detail_id = format!("{id}-detail");

    view! {
        <button
            (attrs)
            id=(id)
            class="cf-decision-card"
            type="button"
            data-state=(state.as_str())
            aria-pressed=(state.is_selected())
            aria-describedby=(detail_id.clone())
            disabled=(state.is_disabled())
        >
            <span class="cf-decision-card__selected" aria-hidden="true">"✓"</span>
            <span class="cf-decision-card__header">
                <span class="cf-decision-card__code">(code)</span>
                status_badge(label: meta_label, tone: tone)
            </span>
            <strong class="cf-decision-card__title">(title)</strong>
            <span class="cf-decision-card__summary" id=(detail_id)>(summary)</span>
            <span class="cf-decision-card__footer">
                <span>(meta_value)</span>
                <span aria-hidden="true">"→"</span>
            </span>
        </button>
    }
}

/// Domain-specific decision card for a travel route.
///
/// Like [`decision_card`], selection remains parent-owned through `attrs`.
#[component]
pub async fn route_option(
    option: RouteOption,
    #[default] state: DecisionState,
    #[default] attrs: Attributes,
) -> Result {
    let RouteOption {
        id,
        bearing,
        title,
        summary,
        distance,
        risk,
    } = option;

    view! {
        decision_card(
            card: DecisionCard::new(
                id,
                bearing,
                title,
                summary,
                risk.label(),
                distance,
            ),
            tone: risk.tone(),
            state: state,
            attrs: attrs,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CompanionState, DecisionCard, DecisionState, ResourceState, RouteOption, RouteRisk,
    };
    use crate::atoms::StatusTone;

    #[test]
    fn decision_state_matches_native_button_semantics() {
        assert!(!DecisionState::Available.is_selected());
        assert!(!DecisionState::Available.is_disabled());
        assert!(DecisionState::Selected.is_selected());
        assert!(!DecisionState::Selected.is_disabled());
        assert!(!DecisionState::Unavailable.is_selected());
        assert!(DecisionState::Unavailable.is_disabled());
    }

    #[test]
    fn informational_states_map_to_semantic_tones() {
        assert_eq!(CompanionState::Steady.tone(), StatusTone::Positive);
        assert_eq!(CompanionState::Alert.tone(), StatusTone::Caution);
        assert_eq!(CompanionState::Distressed.tone(), StatusTone::Critical);

        assert_eq!(ResourceState::Ready.tone(), StatusTone::Positive);
        assert_eq!(ResourceState::Low.tone(), StatusTone::Caution);
        assert_eq!(ResourceState::Critical.tone(), StatusTone::Critical);
        assert_eq!(ResourceState::Depleted.tone(), StatusTone::Critical);
    }

    #[test]
    fn route_risks_have_distinct_labels_and_tones() {
        assert_eq!(RouteRisk::Low.label(), "Low risk");
        assert_eq!(RouteRisk::Elevated.label(), "Elevated risk");
        assert_eq!(RouteRisk::Severe.label(), "Severe risk");
        assert_eq!(RouteRisk::Low.tone(), StatusTone::Positive);
        assert_eq!(RouteRisk::Elevated.tone(), StatusTone::Caution);
        assert_eq!(RouteRisk::Severe.tone(), StatusTone::Critical);
    }

    #[test]
    fn card_content_models_preserve_story_inputs() {
        let card = DecisionCard::new(
            "shelter",
            "DEC / 04",
            "Hold position",
            "Spend fuel and wait for visibility.",
            "Fuel cost",
            "12%",
        );
        assert_eq!(card.id, "shelter");
        assert_eq!(card.meta_value, "12%");

        let route = RouteOption::new(
            "ridge",
            "N / 018",
            "Take the ridge",
            "Higher exposure, stable snowpack.",
            "4.2 KM",
            RouteRisk::Elevated,
        );
        assert_eq!(route.bearing, "N / 018");
        assert_eq!(route.risk, RouteRisk::Elevated);
    }
}
