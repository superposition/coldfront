# Workspace scripts

- `bootstrap` installs the pinned Topcoat and Coatcheck CLIs, then uses Bun to
  restore the exact Playwright/Axe dependencies and Chromium.
- `dev` runs the app and Coatcheck host with hot reload.
- `check` runs Rust formatting, lint, and test gates.
- `test-coatcheck` runs project-specific Playwright interaction checks.

[Back to the repository root](../README.md).
