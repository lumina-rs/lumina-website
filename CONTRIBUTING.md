# Contributing to the Lumina Website

The site is plain HTML and CSS with no framework and no build step, plus two WebAssembly targets built with Trunk — the landing-page widget gallery (`demo/`) and the full Lumina Builder (`builder-app/`). Contributions of prose, pages, and demo code are all welcome, and so are reports of things that are wrong.

## Reporting Problems

You don't need a patch to contribute. Broken pages, wrong or stale documentation, and demo failures all belong in the [issue tracker](https://github.com/lumina-rs/lumina-website/issues). Include:

- **The URL** and what is wrong on it. For prose errors, quote the sentence — a "this is outdated" with the current fact attached is a complete report.
- **Browser and version** for layout or theme problems.
- **GPU and browser** for demo problems. The demo runs on WebGPU, so the browser's `chrome://gpu` or `about:support` page tells us whether it was available at all.

Bugs in Lumina itself, found through the demo, belong in the [Lumina tracker](https://github.com/lumina-rs/lumina/issues); link the two.

## Writing Pages

- **Copy an existing page, or write Markdown for the manual.** Top-level pages share `style.css`; documentation pages under `docs/` add `docs.css` and the sidebar. Long-form Builder manual chapters live as Markdown in `docs-src/builder/` (indexed in `docs-src/nav.toml`) and compile into `docs/builder/` via `./build.sh docs` (`docgen/`).
- **Keep it static.** No frameworks, no bundlers, no build step for HTML. If a page needs JavaScript, inline the few lines it needs.
- **Both themes, every viewport.** Check light and dark with the toggle, and a narrow viewport. The theme is chosen by the visitor, not by us.
- **Accessible by default.** Landmarks carry `aria-label`s, images carry `alt` text, and every control works from the keyboard.
- **Code samples compile.** A snippet on the site is a promise about the API. Paste it into an example against the current crates before publishing it.

### Writing About Lumina

The site describes a project with active peers — iced, egui, Slint, Floem, GPUI, Makepad, and the Linebender stack all exist and move. Write so that a reader who knows them trusts us:

- **Specific, dated, verifiable claims.** "As of mid-2026, none of iced, egui, Slint, or Floem ships backdrop blur" can be checked. "The only Rust framework with real blur" cannot, and invites public correction.
- **Peers are contemporaries,** not past-tense stepping stones.
- **Budgets are budgets.** A frame-time target is a design constraint, not a measured result, unless the page shows the measurement.
- **Own the bets.** Lumina is GPU-only by decision; say so rather than hiding it.

## The WASM Apps

`demo/` depends on `lumina` and `lumina-ui`, and `builder-app/` compiles the sibling `lumina-builder` crate through relative paths, so this repository must be checked out beside them. Build both with:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
./build.sh          # release builds into demo/dist/ and builder-app/dist/
./build.sh serve    # then serve the whole site on http://localhost:8888
```

Because the WASM apps follow the sibling crates' APIs, they break when those move, not when this repo changes. CI builds them on every push and on a weekly schedule for that reason. If a sibling change breaks the demo, the fix belongs here, in the same spirit as updating an example.

## Before You Open a PR

- Open every page you touched from `./build.sh serve`, in both themes.
- Run `trunk build` in `demo/` or `builder-app/` if you touched either target.
- Run `./build.sh docs` if you edited `docs-src/` or `docgen/`.
- Don't commit `docs/builder/`, `demo/dist/`, or `builder-app/dist/`; all three are generated and ignored.

## Reporting Vulnerabilities

If you find a security issue, please report it privately via GitHub Security Advisories on the repository. Do not open a public issue for security vulnerabilities.

## AI-assisted contributions

Using AI to write a patch is welcome here, and needs no apology or disclaimer in
the pull request — it is how most of this codebase was written. What does not
change: you own what you submit, you can explain why it works, and it meets the
same bar as everything else in this repo. A patch nobody can explain is the
problem, whatever wrote it.

## License

By contributing, you agree that your contributions will be dual-licensed under MIT and Apache 2.0, at the user's option.
