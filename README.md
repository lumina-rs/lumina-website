# Lumina Website

Static site for Lumina — landing page, engine overview, Builder overview, documentation,
a live widget-gallery demo, and the full Lumina Builder compiled to WebAssembly.

## Layout

| Path | What it is |
|------|------------|
| `index.html`, `engine.html`, `ui.html`, `try-widgets.html`, `builder.html`, `try-builder.html`, `ai.html`, `gift.html` | Top-level pages. Plain HTML, CSS (`style.css`, `engine.css`, `ui.css`, `builder.css`), and `site.js` — no framework, no build step. |
| `docs/` | Documentation landing page (`index.html`), Rust quickstart (`getting-started.html`), shared `docs.css` / `docs-manual.js`, and generated `docs/builder/` output (gitignored). |
| `docs-src/` | Markdown sources (`builder/*.md`) and `nav.toml` manifest for the Builder Manual. |
| `docgen/` | Lightweight Rust Markdown-to-HTML generator (`pulldown-cmark`) that builds `docs/builder/` and validates all internal links and heading anchors. |
| `assets/` | Real Lumina-rendered captures for the engine showcase, Builder preview, WebGPU fallback, and social card. |
| `demo/` | The compact multi-theme mini-app embedded on the landing page: a Rust crate compiled to WASM with [Trunk](https://trunkrs.dev). |
| `widgets-app/` | The full 10-section `lumina-ui` Widget Gallery (`widgets_demo`) compiled to WASM for `/try-widgets.html`. |
| `builder-app/` | Trunk wrapper that compiles the sibling `lumina-builder` crate to WASM for `/try-builder.html`. |

## Prerequisites

The static pages need nothing. Building the demo needs:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
```

`demo/` resolves `lumina-engine` and `lumina-ui` from crates.io, so it builds standalone. Building `builder-app/` compiles the sibling `lumina-builder` repository via `../../lumina-builder`, so `./build.sh` expects `lumina-builder/` alongside `lumina-website/`:

```
workspace/
├── lumina-builder/
└── lumina-website/
```

## Building and serving

```sh
./build.sh          # build docs/builder/, demo/dist/, and builder-app/dist/ (release)
./build.sh docs     # rebuild only docs/builder/ from docs-src/ (fast, no trunk needed)
./build.sh serve    # build everything, then serve the whole site on http://localhost:8888
```

`docs/builder/`, `demo/dist/`, `widgets-app/dist/`, and `builder-app/dist/` are generated and gitignored; the landing page embeds `demo/dist/index.html`, `/try-widgets.html` embeds `widgets-app/dist/index.html`, and `/try-builder.html` embeds `builder-app/dist/index.html`.

## Deploying

The deployable artifact is this directory as-is, plus freshly built `demo/dist/` and
`builder-app/dist/`. Any static host works — there is no server-side code.

## Contributing

Corrections and new pages are welcome, and so are reports of anything wrong — open an [issue](https://github.com/lumina-rs/lumina-website/issues). See [CONTRIBUTING.md](CONTRIBUTING.md) for page conventions, how we write about Lumina and its peers, and how to build the demo.

## AI built, human stewarded

This site, like the rest of the project, is written with AI, and stewarded by a person. Direction, architecture,
review, and the decision to merge anything are human, and someone who can say
why the code is there answers for it when it turns out to be wrong.

That is said here rather than left to be inferred from the commit history.
Judge it the way you would judge any dependency you are thinking of taking on:
read the source, run the tests, point it at the thing you actually need to
build. Where it falls short, [open an issue](https://github.com/lumina-rs/lumina-website/issues)
and it gets fixed.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option. This covers the site's prose and markup as well as the demo
crate — the same terms as the engine it documents.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
