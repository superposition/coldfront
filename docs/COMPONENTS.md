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
| Motion tokens | Behavior | Short, deliberate transitions only. Respect reduced-motion preferences. |

## Atoms

| Component | Purpose | Initial states |
| --- | --- | --- |
| `wordmark` | Compact Cold Front identity for headers and footers | Default |
| `eyebrow` | Labels sections as transmissions, sectors, or editions | Default |
| `signal_chip` | Shows a live/active signal without becoming a button | Active |
| `action_link` | Primary or secondary navigation action | Primary, quiet |

## Molecules

| Component | Built from | Purpose |
| --- | --- | --- |
| `signal_card` | Eyebrow + metric + detail | Small piece of world-state telemetry |
| `dispatch_item` | Code + title + summary | Editorial/game update row |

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
