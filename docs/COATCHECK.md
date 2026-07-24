# Coatcheck integration

Coatcheck is the standalone Topcoat-native component workbench platform. Cold
Front supplies the production components, story registry, and brand CSS in
this repository; the reusable contracts live in the separate
`superposition/coatcheck` repository.

## Reference conventions

The first catalog adapts the useful structure already proven in Nuzzl:

- Atomic sorting: Foundations, Atoms, Molecules, Patterns, Templates
- Mobile-first default canvas at 393 × 852 and desktop at 1280 × 900
- Explicit typed args and controls
- `Playground`, named state, `ContractMatrix`, composed scene, and token stories
- Stable story IDs for direct test URLs
- One global preview wrapper plus local CSS for each story family

Cold Front does not copy Nuzzl's palette, pet assets, commerce state, or
Solid/Astro wiring. Coatcheck owns only neutral workbench behavior.

## The useful Storybook model

| Storybook concept | Coatcheck equivalent |
| --- | --- |
| Story | A named production-component state selected in the left sidebar |
| Args | Live values passed into the selected component |
| ArgTypes | Rust metadata describing a prop's type, default, control, options, and purpose |
| Canvas | The isolated center preview |
| Globals | Viewport and surface controls applied to every story |
| Controls panel | The bottom panel that edits props in real time |
| Docs/ArgTypes | The bottom “Props contract” table |
| Decorator/context | The selected scene around the production component |

This follows Storybook's official model: [stories describe component
states](https://storybook.js.org/docs/writing-stories),
[args make those states live-editable](https://storybook.js.org/docs/writing-stories/args),
[Controls exposes the args graphically](https://storybook.js.org/docs/essentials/controls),
and global toolbar controls provide
[viewports](https://storybook.js.org/docs/essentials/viewport) and
[backgrounds](https://storybook.js.org/docs/essentials/backgrounds).

## What works now

- Seven selectable stories across atoms, molecules, and organisms
- Live string and variant controls in a persistent bottom panel
- Prop name, Rust type, control type, default, source, and purpose
- Wide (1280), tablet (768), and mobile (393) scenes
- Ink, ice, and grid surfaces
- Four one-click scene presets
- Reset all args
- Registry validation for duplicate stories and props
- Container-aware responsive previews

## Why it does not reload

Coatcheck uses two levels of Topcoat reactivity:

1. Sidebar selection, panel selection, viewport, and surface are browser
   signals. They update immediately without contacting the server.
2. Editable component props are passed to Topcoat shards. A prop change asks
   Rust to render only that production component, then swaps that small HTML
   fragment. The page and workbench state remain in place.

There is no JavaScript app bundle and no duplicate demo component.

## Next essentials

The next order should follow the same value curve as Storybook:

1. Search and keyboard story navigation
2. Story IDs and args encoded in the URL for shareable states
3. Save current args as a named Rust story
4. Actions panel for emitted events
5. Interaction scripts with step-by-step results
6. Render, accessibility, and screenshot checks

Storybook treats every rendered story as a basic render test and adds
interaction scripts for stateful behavior. Coatcheck should take the same path
after the live story/args loop is stable:
[Storybook testing model](https://storybook.js.org/docs/writing-tests).
