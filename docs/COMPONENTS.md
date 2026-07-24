# Cold Front component glossary

This is the human-readable contract for the first component system. The
machine-readable copy lives in `crates/coldfront-ui/src/glossary.rs` and is
rendered by Coatcheck.

## Foundations

| Name | Role | Contract |
| --- | --- | --- |
| Color tokens | Atmosphere | Ink, ice, signal, warning, line, and muted values are the only brand colors used by components. |
| Type tokens | Voice | Condensed display type for the title; neutral system sans and mono for operational copy. |
| Spacing tokens | Rhythm | A compact 4/8/12/16 scale grows into 24/32/48/64 section spacing. |
| Motion tokens | Behavior | 120–180ms feedback with custom ease-out and ease-in-out curves. Reduced motion removes spatial transforms while retaining brief color and opacity cues. |

## Atoms

| Component | Purpose | Initial states |
| --- | --- | --- |
| `wordmark` | Compact Cold Front identity for headers and footers | Default |
| `eyebrow` | Labels sections as transmissions, sectors, or editions | Default |
| `signal_chip` | Shows a live/active signal without becoming a button | Active |
| `status_badge` | Shows semantic state without becoming an action | Neutral, positive, caution, critical |
| `vital_meter` | Exposes a clamped percentage with ARIA meter semantics | Stable, strained, critical |
| `action_link` | Primary or secondary navigation action | Primary, quiet |

## Molecules

| Component | Built from | Purpose |
| --- | --- | --- |
| `signal_card` | Eyebrow + metric + detail | Small piece of world-state telemetry |
| `dispatch_item` | Code + title + summary | Editorial/game update row |
| `companion_card` | Eyebrow + status badge + vital meters | Informational companion condition and trust readout |
| `resource_card` | Eyebrow + status badge + vital meter | Informational carried-resource readout |
| `decision_card` | Status badge + title + summary + metadata | Native pressable decision with parent-owned selection |
| `route_option` | Decision card + risk and distance | Route-specific decision using the same interaction contract |

### Card interaction contract

- `companion_card` and `resource_card` are informational `<article>` elements.
  They never lift or scale on hover.
- `decision_card` and `route_option` render native
  `<button type="button">` elements. This gives Enter/Space activation and
  disabled behavior without custom keyboard handlers.
- The card does not create a signal. Its `attrs: Attributes` argument forwards
  parent-owned Topcoat bindings such as `@click`, `:aria-pressed`, and
  `:data-state` onto the button.
- Pointer-fine hover lifts an available decision by two pixels. Press feedback
  scales it briefly. Selected state uses an out-of-flow indicator, so no layout
  changes are animated.
- Reduced-motion mode removes lift and scale while retaining 120ms
  color/opacity feedback.

Parent-owned Topcoat state:

```rust
view! {
    signal selected_route = String::from("ridge");

    route_option(
        option: RouteOption::new(
            "ridge",
            "N / 018",
            "Take the ridge",
            "Higher exposure, but the snowpack is stable.",
            "4.2 KM",
            RouteRisk::Elevated,
        ),
        state: DecisionState::Selected,
        attrs: attributes! {
            :aria-pressed=$(selected_route.get() == "ridge")
            @click=$(|_event| selected_route.set(String::from("ridge")))
        },
    )
}
```

## Organisms

| Component | Built from | Purpose |
| --- | --- | --- |
| `command_header` | Wordmark + navigation + signal chip | Global site orientation |
| `hero_transmission` | Eyebrow + title + actions + signal cards | First-contact game statement |
| `briefing_grid` | Eyebrow + dispatch items | Expanding world/news surface |
| `field_footer` | Wordmark + operational metadata | Quiet site close |

## Template

| Component | Purpose |
| --- | --- |
| `landing_shell` | Composes the first Cold Front landing page from the organisms above. |

## Naming rules

- Component names describe their role, not their current appearance.
- A molecule contains multiple atoms and represents one small unit of meaning.
- An organism owns a section-level layout.
- A template composes organisms but does not introduce new atom styling.
- Coatcheck must import the production component. It may add a canvas
  wrapper, notes, and test metadata, but not a duplicate implementation.
