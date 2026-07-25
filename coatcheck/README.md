# Coatcheck browser checks

This folder contains Cold Front’s project-specific Playwright checks for the
isolated Coatcheck frames. The tests assert stable routes, selectors, native
pointer and keyboard behavior, disabled controls, and reduced-motion behavior.

Screenshots are review artifacts written under `.coatcheck/artifacts`; they are
not pixel baselines. The suite intentionally avoids timing assertions, raw HTML
snapshots, and DOM implementation details.

The installed Coatcheck CLI generates Playwright configuration from
`Coatcheck.toml`, combines manifest-driven checks with this custom glob, and
runs them together. Run it from the [repository root](../README.md):

```sh
./scripts/test-coatcheck
```

When developing the adjacent Coatcheck crate before installing its CLI, the
equivalent fallback is:

```sh
cargo run --manifest-path ../coatcheck/Cargo.toml -- test
```
