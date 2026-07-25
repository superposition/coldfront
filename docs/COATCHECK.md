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

- Twenty-two registered stories across foundations, atoms, molecules,
  organisms, and product scenes
- Four card-system playgrounds: companion, resource, route, and generic decision
- Four state matrices for the same card families
- One combined field-choice scene with companion, supplies, and route selection
- Live string and variant controls in a persistent bottom panel
- Prop name, Rust type, control type, default, source, and purpose
- Wide (1280), tablet (768), and mobile (393) scenes
- Ink, ice, and grid surfaces
- Four one-click scene presets
- Reset all args
- Registry validation for duplicate stories and props
- Container-aware responsive previews
- Versioned JSON manifest at `/__coatcheck/manifest.json`
- Runner-compatible query frames at `/__coatcheck/frame?story={story_id}`
- Stable human-facing frames at `/__coatcheck/frame/{story_id}`
- Pointer, keyboard, disabled, and reduced-motion checks using stable selectors
- PNG review artifacts without pixel baselines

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
5. More interaction scripts with step-by-step results
6. Broader render and accessibility checks

Storybook treats every rendered story as a basic render test and adds
interaction scripts for stateful behavior. Coatcheck should take the same path
after the live story/args loop is stable:
[Storybook testing model](https://storybook.js.org/docs/writing-tests).

## Manifest adapter boundary

Cold Front converts its static `Catalog` into Coatcheck’s version-1 JSON wire
contract in one `manifest_adapter` module inside the host. The current
Coatcheck 0.2 runner constructs query-based frame URLs, so the manifest keeps
`/__coatcheck/frame?story=…` as its machine contract. The host also exposes the
clearer direct path form for people and project-specific tests.

If the 0.2 contract later gains path templates, only this adapter and the query
compatibility route need to change; the catalog and component renderers do not.
