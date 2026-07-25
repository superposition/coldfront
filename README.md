# Cold Front

Cold Front is a game website built in Rust with
[Topcoat](https://github.com/tokio-rs/topcoat) and Tokio. It presents a
fictional Arctic espionage mission: intercept the courier, verify every
transmission, and reach extraction before satellite cover returns.

This repository contains two servers that share one real component library:

- `coldfront` — the public game website on port `3100`
- `coldfront-coatcheck` — a Storybook-like component workbench on port `3101`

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

`bootstrap` installs the project-local CLI with
`cargo install coatcheck --version 0.2.0 --locked`. For global use, run
`cargo install coatcheck --locked`.

Then open:

- Cold Front: <http://127.0.0.1:3100>
- Coatcheck: <http://127.0.0.1:3101>
- Coatcheck manifest: <http://127.0.0.1:3101/__coatcheck/manifest.json>
- Direct story frame: `http://127.0.0.1:3101/__coatcheck/frame/{story_id}`

Topcoat rebuilds and reloads each server when Rust or component files change.

## Check the workspace

```sh
./scripts/check
```

Run the selector-driven browser checks separately:

```sh
./scripts/test-coatcheck
```

They exercise the route and generic decision cards with pointer, keyboard,
disabled, and reduced-motion cases. Screenshots are review artifacts, not
pixel baselines. Coatcheck generates its Playwright configuration from
`Coatcheck.toml` and includes the project-specific checks under `coatcheck/`.

## Export for GitHub Pages

Cold Front can be built as a static site without running the Topcoat server:

```sh
./scripts/export-pages
python3 -m http.server 8000 --directory dist
```

Open <http://127.0.0.1:8000> to inspect the same production components that
will be published. The export writes relative asset links, so it works from a
GitHub Pages project path such as `https://superposition.github.io/coldfront/`.
Generated files stay in the ignored `dist/` directory.

The [`Pages` workflow](.github/workflows/pages.yml) exports and deploys the site
after changes reach `main`. In the repository's **Settings → Pages** screen,
select **GitHub Actions** as the source once. Authentication is optional; add a
repository Actions variable named `CLERK_PUBLISHABLE_KEY` only when the Clerk
application accepts the GitHub Pages domain.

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

## Repository map

- [Applications](apps/README.md)
  - [Cold Front server](apps/coldfront/README.md)
  - [Cold Front server source](apps/coldfront/src/README.md)
- [Shared crates](crates/README.md)
  - [Cold Front UI crate](crates/coldfront-ui/README.md)
  - [UI source](crates/coldfront-ui/src/README.md)
- [Coatcheck browser checks](coatcheck/README.md)
- [Documentation](docs/README.md)
  - [Component glossary](docs/COMPONENTS.md)
  - [Coatcheck integration](docs/COATCHECK.md)
  - [Product plan](docs/PLAN.md)
- [Workspace scripts](scripts/README.md)
- [Developer tools](tools/README.md)
  - [Cold Front Coatcheck host](tools/coldfront-coatcheck/README.md)
  - [Coatcheck host source](tools/coldfront-coatcheck/src/README.md)
- [GitHub automation](.github/README.md)
  - [Workflows](.github/workflows/README.md)
