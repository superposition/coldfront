use topcoat::{
    Result,
    view::{component, view},
};

/// Semantic color roles shared by status-bearing components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusTone {
    /// Informational state without an implied outcome.
    #[default]
    Neutral,
    /// Stable or favorable state.
    Positive,
    /// State that needs attention soon.
    Caution,
    /// Immediate danger or failure.
    Critical,
}

impl StatusTone {
    /// Returns the stable value rendered to `data-tone`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Positive => "positive",
            Self::Caution => "caution",
            Self::Critical => "critical",
        }
    }
}

/// Semantic condition of a percentage-based vital.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VitalState {
    /// The vital has comfortable capacity.
    #[default]
    Stable,
    /// The vital is usable but under pressure.
    Strained,
    /// The vital is close to failure.
    Critical,
}

impl VitalState {
    /// Derives a default state for a remaining-capacity percentage.
    #[must_use]
    pub const fn from_percent(percent: u8) -> Self {
        match clamp_percent(percent) {
            0..=29 => Self::Critical,
            30..=64 => Self::Strained,
            _ => Self::Stable,
        }
    }

    /// Returns the human-readable condition used by assistive technology.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Strained => "Strained",
            Self::Critical => "Critical",
        }
    }

    /// Returns the semantic tone associated with the condition.
    #[must_use]
    pub const fn tone(self) -> StatusTone {
        match self {
            Self::Stable => StatusTone::Positive,
            Self::Strained => StatusTone::Caution,
            Self::Critical => StatusTone::Critical,
        }
    }
}

/// Clamps a percentage to the range accepted by the meter atom.
#[must_use]
pub const fn clamp_percent(value: u8) -> u8 {
    if value > 100 { 100 } else { value }
}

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

/// Renders a concise, non-interactive status label.
#[component]
pub async fn status_badge(#[into] label: String, #[default] tone: StatusTone) -> Result {
    view! {
        <span class="cf-status-badge" data-tone=(tone.as_str())>
            <span class="cf-status-badge__mark" aria-hidden="true"></span>
            (label)
        </span>
    }
}

/// Renders a labeled percentage meter with explicit accessible values.
#[component]
pub async fn vital_meter(#[into] label: String, value: u8, #[default] state: VitalState) -> Result {
    let value = clamp_percent(value);
    let value_label = format!("{value}%");
    let value_text = format!("{value}% — {}", state.label());
    let style = format!("--cf-vital-value: {value}%");

    view! {
        <div class="cf-vital-meter" data-tone=(state.tone().as_str())>
            <div class="cf-vital-meter__label">
                <span>(label.clone())</span>
                <strong>(value_label)</strong>
            </div>
            <div
                class="cf-vital-meter__track"
                role="meter"
                aria-label=(label)
                aria-valuemin="0"
                aria-valuemax="100"
                aria-valuenow=(value)
                aria-valuetext=(value_text)
                style=(style)
            >
                <span class="cf-vital-meter__fill"></span>
            </div>
        </div>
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

#[cfg(test)]
mod tests {
    use super::{StatusTone, VitalState, clamp_percent};

    #[test]
    fn status_tones_have_stable_attribute_values() {
        assert_eq!(StatusTone::Neutral.as_str(), "neutral");
        assert_eq!(StatusTone::Positive.as_str(), "positive");
        assert_eq!(StatusTone::Caution.as_str(), "caution");
        assert_eq!(StatusTone::Critical.as_str(), "critical");
    }

    #[test]
    fn vital_state_thresholds_cover_the_meter_range() {
        assert_eq!(VitalState::from_percent(0), VitalState::Critical);
        assert_eq!(VitalState::from_percent(29), VitalState::Critical);
        assert_eq!(VitalState::from_percent(30), VitalState::Strained);
        assert_eq!(VitalState::from_percent(64), VitalState::Strained);
        assert_eq!(VitalState::from_percent(65), VitalState::Stable);
        assert_eq!(VitalState::from_percent(100), VitalState::Stable);
    }

    #[test]
    fn percentages_are_clamped_before_rendering() {
        assert_eq!(clamp_percent(73), 73);
        assert_eq!(clamp_percent(255), 100);
    }
}
