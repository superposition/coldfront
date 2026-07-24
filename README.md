# Cold Front

Cold Front is a game website built in Rust with
[Topcoat](https://github.com/tokio-rs/topcoat) and Tokio. It is the
male-oriented counterpart to the pet-story product direction: a terse,
field-journal experience about companionship, survival, and the world beyond
the whiteout.

This repository contains two servers that share one real component library:

- `coldfront` — the public game website on port `3000`
- `coldfront-coatcheck` — a Storybook-like component workbench on port `3001`

The component library lives in `crates/coldfront-ui` and follows an atomic
structure:

```text
tokens -> atoms -> molecules -> organisms -> templates/pages
```

Both servers import those components directly. The workbench consumes the
standalone [`coatcheck`](https://github.com/superposition/coatcheck) crate;
Coatcheck stays product-neutral while Cold Front owns its components, stories,
and visual language.

## Start both servers

```sh
./scripts/bootstrap
./scripts/dev
```

Then open:

- Cold Front: <http://127.0.0.1:3000>
- Coatcheck: <http://127.0.0.1:3001>

Topcoat rebuilds and reloads each server when Rust or component files change.

## Check the workspace

```sh
./scripts/check
```

The initial component glossary is in
[`docs/COMPONENTS.md`](docs/COMPONENTS.md), and the proposed product/design
sequence is in [`docs/PLAN.md`](docs/PLAN.md). The Storybook-to-Coatcheck
workbench model is documented in [`docs/COATCHECK.md`](docs/COATCHECK.md).

## Authentication

This checkout is linked to its own Clerk development application. Local keys
live only in ignored `.env.local`; never add them to stories, snapshots, or
source. Login will use official ClerkJS in the browser and verified Clerk
session JWTs at the Rust boundary.

## Framework note

Topcoat `0.4.0` is intentionally pinned because the framework is early-stage
and its maintainers warn that breaking changes should be expected. The
workspace toolchain is pinned separately for reproducible builds.
