//! Typed design-token access for Cold Front.
//!
//! Each token family has its own marker type, so APIs can distinguish a color
//! from spacing or motion at compile time. The family modules expose named
//! constants for direct use and `ALL` slices for component-workbench stories.

use std::marker::PhantomData;

/// A CSS design token belonging to the marker family `K`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DesignToken<K> {
    /// The CSS custom-property name.
    pub name: &'static str,
    /// The raw CSS value.
    pub value: &'static str,
    family: PhantomData<fn() -> K>,
}

impl<K> DesignToken<K> {
    /// Creates a token with a CSS custom-property name and value.
    #[must_use]
    pub const fn new(name: &'static str, value: &'static str) -> Self {
        Self {
            name,
            value,
            family: PhantomData,
        }
    }
}

/// Marker type for color tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {}

/// Marker type for typography tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Typography {}

/// Marker type for spacing tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Spacing {}

/// Marker type for radius tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Radius {}

/// Marker type for shadow tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shadow {}

/// Marker type for motion tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Motion {}

/// Cold Front color roles declared in `coldfront.css`.
pub mod color {
    use super::{Color, DesignToken};

    pub const INK: DesignToken<Color> = DesignToken::new("--cf-ink", "#07100e");
    pub const INK_SOFT: DesignToken<Color> = DesignToken::new("--cf-ink-soft", "#0d1815");
    pub const ICE: DesignToken<Color> = DesignToken::new("--cf-ice", "#dce8df");
    pub const ICE_BRIGHT: DesignToken<Color> = DesignToken::new("--cf-ice-bright", "#f2f7f3");
    pub const MUTED: DesignToken<Color> = DesignToken::new("--cf-muted", "#83938a");
    pub const LINE: DesignToken<Color> = DesignToken::new("--cf-line", "rgba(220, 232, 223, 0.18)");
    pub const LINE_STRONG: DesignToken<Color> =
        DesignToken::new("--cf-line-strong", "rgba(220, 232, 223, 0.38)");
    pub const SIGNAL: DesignToken<Color> = DesignToken::new("--cf-signal", "#bbff45");
    pub const WARNING: DesignToken<Color> = DesignToken::new("--cf-warning", "#ff714b");

    pub const ALL: &[DesignToken<Color>] = &[
        INK,
        INK_SOFT,
        ICE,
        ICE_BRIGHT,
        MUTED,
        LINE,
        LINE_STRONG,
        SIGNAL,
        WARNING,
    ];
}

/// Cold Front font stacks declared in `coldfront.css`.
pub mod typography {
    use super::{DesignToken, Typography};

    pub const DISPLAY: DesignToken<Typography> = DesignToken::new(
        "--cf-display",
        "\"Arial Narrow\", \"Helvetica Neue\", Arial, sans-serif",
    );
    pub const SANS: DesignToken<Typography> = DesignToken::new(
        "--cf-sans",
        "Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, \"Segoe UI\", sans-serif",
    );
    pub const MONO: DesignToken<Typography> = DesignToken::new(
        "--cf-mono",
        "\"SFMono-Regular\", Consolas, \"Liberation Mono\", monospace",
    );

    pub const ALL: &[DesignToken<Typography>] = &[DISPLAY, SANS, MONO];
}

/// A compact spacing scale derived from the recurring layout values in
/// `coldfront.css`.
pub mod spacing {
    use super::{DesignToken, Spacing};

    pub const THREE_XS: DesignToken<Spacing> = DesignToken::new("--cf-space-3xs", "2px");
    pub const TWO_XS: DesignToken<Spacing> = DesignToken::new("--cf-space-2xs", "4px");
    pub const XS: DesignToken<Spacing> = DesignToken::new("--cf-space-xs", "8px");
    pub const SM: DesignToken<Spacing> = DesignToken::new("--cf-space-sm", "12px");
    pub const MD: DesignToken<Spacing> = DesignToken::new("--cf-space-md", "16px");
    pub const LG: DesignToken<Spacing> = DesignToken::new("--cf-space-lg", "24px");
    pub const XL: DesignToken<Spacing> = DesignToken::new("--cf-space-xl", "32px");
    pub const TWO_XL: DesignToken<Spacing> = DesignToken::new("--cf-space-2xl", "48px");
    pub const THREE_XL: DesignToken<Spacing> = DesignToken::new("--cf-space-3xl", "72px");

    pub const ALL: &[DesignToken<Spacing>] =
        &[THREE_XS, TWO_XS, XS, SM, MD, LG, XL, TWO_XL, THREE_XL];
}

/// Corner treatments used by the application and Coatcheck chrome.
pub mod radius {
    use super::{DesignToken, Radius};

    pub const XS: DesignToken<Radius> = DesignToken::new("--cf-radius-xs", "2px");
    pub const SM: DesignToken<Radius> = DesignToken::new("--cf-radius-sm", "3px");
    pub const MD: DesignToken<Radius> = DesignToken::new("--cf-radius-md", "4px");
    pub const ROUND: DesignToken<Radius> = DesignToken::new("--cf-radius-round", "50%");

    pub const ALL: &[DesignToken<Radius>] = &[XS, SM, MD, ROUND];
}

/// Elevation, focus, and signal effects used in `coldfront.css`.
pub mod shadow {
    use super::{DesignToken, Shadow};

    pub const SIGNAL: DesignToken<Shadow> = DesignToken::new(
        "--cf-shadow-signal",
        "0 0 0 4px rgba(187, 255, 69, 0.08), 0 0 18px rgba(187, 255, 69, 0.45)",
    );
    pub const SIGNAL_TIGHT: DesignToken<Shadow> = DesignToken::new(
        "--cf-shadow-signal-tight",
        "0 0 10px rgba(187, 255, 69, 0.5)",
    );
    pub const RAISED: DesignToken<Shadow> =
        DesignToken::new("--cf-shadow-raised", "0 12px 40px rgba(25, 35, 30, 0.13)");
    pub const FOCUS: DesignToken<Shadow> =
        DesignToken::new("--cf-shadow-focus", "0 0 0 2px rgba(111, 150, 47, 0.12)");

    pub const ALL: &[DesignToken<Shadow>] = &[SIGNAL, SIGNAL_TIGHT, RAISED, FOCUS];
}

/// Durations and easing used for Cold Front interaction feedback.
pub mod motion {
    use super::{DesignToken, Motion};

    pub const PRESS: DesignToken<Motion> = DesignToken::new("--cf-motion-press", "120ms");
    pub const QUICK: DesignToken<Motion> = DesignToken::new("--cf-motion-quick", "160ms");
    pub const BASE: DesignToken<Motion> = DesignToken::new("--cf-motion-base", "180ms");
    pub const STANDARD_EASE: DesignToken<Motion> = DesignToken::new("--cf-ease-standard", "ease");
    pub const EASE_OUT: DesignToken<Motion> =
        DesignToken::new("--cf-ease-out", "cubic-bezier(0.23, 1, 0.32, 1)");
    pub const EASE_IN_OUT: DesignToken<Motion> =
        DesignToken::new("--cf-ease-in-out", "cubic-bezier(0.77, 0, 0.175, 1)");

    pub const ALL: &[DesignToken<Motion>] =
        &[PRESS, QUICK, BASE, STANDARD_EASE, EASE_OUT, EASE_IN_OUT];
}

/// All token families in one iterable registry.
#[derive(Clone, Copy, Debug)]
pub struct TokenRegistry {
    pub colors: &'static [DesignToken<Color>],
    pub typography: &'static [DesignToken<Typography>],
    pub spacing: &'static [DesignToken<Spacing>],
    pub radii: &'static [DesignToken<Radius>],
    pub shadows: &'static [DesignToken<Shadow>],
    pub motion: &'static [DesignToken<Motion>],
}

impl TokenRegistry {
    /// Returns the total number of registered tokens.
    #[must_use]
    pub const fn len(self) -> usize {
        self.colors.len()
            + self.typography.len()
            + self.spacing.len()
            + self.radii.len()
            + self.shadows.len()
            + self.motion.len()
    }

    /// Returns whether the registry contains no tokens.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }
}

/// The canonical Cold Front token registry.
pub const REGISTRY: TokenRegistry = TokenRegistry {
    colors: color::ALL,
    typography: typography::ALL,
    spacing: spacing::ALL,
    radii: radius::ALL,
    shadows: shadow::ALL,
    motion: motion::ALL,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{
        DesignToken, REGISTRY, TokenRegistry, color, motion, radius, shadow, spacing, typography,
    };

    fn pairs(registry: TokenRegistry) -> impl Iterator<Item = (&'static str, &'static str)> {
        fn pair<K>(token: &DesignToken<K>) -> (&'static str, &'static str) {
            (token.name, token.value)
        }

        registry
            .colors
            .iter()
            .map(pair)
            .chain(registry.typography.iter().map(pair))
            .chain(registry.spacing.iter().map(pair))
            .chain(registry.radii.iter().map(pair))
            .chain(registry.shadows.iter().map(pair))
            .chain(registry.motion.iter().map(pair))
    }

    #[test]
    fn token_names_are_unique() {
        let mut names = BTreeSet::new();

        for (name, _) in pairs(REGISTRY) {
            assert!(names.insert(name), "duplicate token name: {name}");
        }

        assert_eq!(names.len(), REGISTRY.len());
    }

    #[test]
    fn token_names_and_values_are_not_empty() {
        for (name, value) in pairs(REGISTRY) {
            assert!(!name.trim().is_empty(), "token name must not be empty");
            assert!(
                !value.trim().is_empty(),
                "token value must not be empty: {name}"
            );
        }
    }

    #[test]
    fn registry_contains_every_family() {
        assert_eq!(REGISTRY.colors, color::ALL);
        assert_eq!(REGISTRY.typography, typography::ALL);
        assert_eq!(REGISTRY.spacing, spacing::ALL);
        assert_eq!(REGISTRY.radii, radius::ALL);
        assert_eq!(REGISTRY.shadows, shadow::ALL);
        assert_eq!(REGISTRY.motion, motion::ALL);
        assert!(!REGISTRY.is_empty());
    }
}
