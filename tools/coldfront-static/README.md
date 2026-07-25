# Cold Front static exporter

This package renders the canonical `coldfront-ui` landing page into portable
HTML, CSS, and JavaScript for GitHub Pages. It does not depend on Coatcheck and
does not copy the component markup into a second UI implementation.

From the repository root:

```sh
cargo run --locked -p coldfront-static -- dist
```

The optional final argument selects the output directory. The exporter creates
`index.html`, `404.html`, `.nojekyll`, and the `assets/` directory.
