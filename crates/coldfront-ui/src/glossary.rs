#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Foundation,
    Atom,
    Molecule,
    Organism,
    Template,
}

impl Tier {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Foundation => "Foundations",
            Self::Atom => "Atoms",
            Self::Molecule => "Molecules",
            Self::Organism => "Organisms",
            Self::Template => "Templates",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentDoc {
    pub id: &'static str,
    pub name: &'static str,
    pub tier: Tier,
    pub purpose: &'static str,
    pub source: &'static str,
    pub states: &'static [&'static str],
}

pub const COMPONENTS: &[ComponentDoc] = &[
    ComponentDoc {
        id: "color-tokens",
        name: "Color tokens",
        tier: Tier::Foundation,
        purpose: "The atmospheric palette shared by the site and workbench.",
        source: "crates/coldfront-ui/src/coldfront.css",
        states: &["ink", "ice", "signal", "warning", "muted"],
    },
    ComponentDoc {
        id: "motion-tokens",
        name: "Motion tokens",
        tier: Tier::Foundation,
        purpose: "Brief interaction timings with explicit ease-out and ease-in-out curves.",
        source: "crates/coldfront-ui/src/tokens.rs",
        states: &["press", "quick", "base", "ease-out", "ease-in-out"],
    },
    ComponentDoc {
        id: "wordmark",
        name: "Wordmark",
        tier: Tier::Atom,
        purpose: "Compact Cold Front identity for navigation and sign-off.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["default"],
    },
    ComponentDoc {
        id: "eyebrow",
        name: "Eyebrow",
        tier: Tier::Atom,
        purpose: "Operational label for transmissions and sections.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["default"],
    },
    ComponentDoc {
        id: "signal-chip",
        name: "Signal chip",
        tier: Tier::Atom,
        purpose: "A concise, non-interactive live status.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["active"],
    },
    ComponentDoc {
        id: "status-badge",
        name: "Status badge",
        tier: Tier::Atom,
        purpose: "A concise semantic label for informational component state.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["neutral", "positive", "caution", "critical"],
    },
    ComponentDoc {
        id: "vital-meter",
        name: "Vital meter",
        tier: Tier::Atom,
        purpose: "An accessible percentage readout for remaining condition or capacity.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["stable", "strained", "critical"],
    },
    ComponentDoc {
        id: "action-link",
        name: "Action link",
        tier: Tier::Atom,
        purpose: "A navigational action with explicit hierarchy.",
        source: "crates/coldfront-ui/src/atoms.rs",
        states: &["primary", "quiet"],
    },
    ComponentDoc {
        id: "signal-card",
        name: "Signal card",
        tier: Tier::Molecule,
        purpose: "A small unit of field-state telemetry.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &["nominal", "warning"],
    },
    ComponentDoc {
        id: "dispatch-item",
        name: "Dispatch item",
        tier: Tier::Molecule,
        purpose: "An editorial row for news, lore, or development notes.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &["default"],
    },
    ComponentDoc {
        id: "companion-card",
        name: "Companion card",
        tier: Tier::Molecule,
        purpose: "An informational readout for companion condition and trust.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &["steady", "alert", "distressed"],
    },
    ComponentDoc {
        id: "resource-card",
        name: "Resource card",
        tier: Tier::Molecule,
        purpose: "An informational readout for a carried survival resource.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &["ready", "low", "critical", "depleted"],
    },
    ComponentDoc {
        id: "decision-card",
        name: "Decision card",
        tier: Tier::Molecule,
        purpose: "A native button card whose selection state is owned by its parent.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &["available", "selected", "unavailable"],
    },
    ComponentDoc {
        id: "route-option",
        name: "Route option",
        tier: Tier::Molecule,
        purpose: "A route-specific decision card with distance and risk metadata.",
        source: "crates/coldfront-ui/src/molecules.rs",
        states: &[
            "low-risk",
            "elevated-risk",
            "severe-risk",
            "selected",
            "unavailable",
        ],
    },
    ComponentDoc {
        id: "command-header",
        name: "Command header",
        tier: Tier::Organism,
        purpose: "Global identity, navigation, and transmission state.",
        source: "crates/coldfront-ui/src/organisms.rs",
        states: &["desktop", "compact"],
    },
    ComponentDoc {
        id: "hero-transmission",
        name: "Hero transmission",
        tier: Tier::Organism,
        purpose: "First-contact statement and field condition readout.",
        source: "crates/coldfront-ui/src/organisms.rs",
        states: &["desktop", "mobile"],
    },
    ComponentDoc {
        id: "briefing-grid",
        name: "Briefing grid",
        tier: Tier::Organism,
        purpose: "Expandable archive of world and product dispatches.",
        source: "crates/coldfront-ui/src/organisms.rs",
        states: &["default"],
    },
    ComponentDoc {
        id: "field-footer",
        name: "Field footer",
        tier: Tier::Organism,
        purpose: "Site sign-off and quiet operational metadata.",
        source: "crates/coldfront-ui/src/organisms.rs",
        states: &["default"],
    },
    ComponentDoc {
        id: "landing-shell",
        name: "Landing shell",
        tier: Tier::Template,
        purpose: "The initial composition of all public-site organisms.",
        source: "crates/coldfront-ui/src/organisms.rs",
        states: &["default"],
    },
];

pub fn by_tier(tier: Tier) -> impl Iterator<Item = &'static ComponentDoc> {
    COMPONENTS
        .iter()
        .filter(move |component| component.tier == tier)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{COMPONENTS, Tier};

    #[test]
    fn component_ids_are_unique() {
        let ids = COMPONENTS
            .iter()
            .map(|component| component.id)
            .collect::<BTreeSet<_>>();

        assert_eq!(ids.len(), COMPONENTS.len());
    }

    #[test]
    fn every_atomic_tier_has_a_component() {
        for tier in [
            Tier::Foundation,
            Tier::Atom,
            Tier::Molecule,
            Tier::Organism,
            Tier::Template,
        ] {
            assert!(COMPONENTS.iter().any(|component| component.tier == tier));
        }
    }

    #[test]
    fn every_component_points_to_source_and_states() {
        for component in COMPONENTS {
            assert!(!component.source.is_empty());
            assert!(!component.states.is_empty());
        }
    }
}
