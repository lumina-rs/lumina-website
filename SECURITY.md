# Security Policy

## Reporting a Vulnerability

Report privately through [GitHub Security Advisories](https://github.com/lumina-rs/lumina-website/security/advisories/new) — the **Report a vulnerability** button on the Security tab. Please don't open a public issue for a security problem.

Include what you'd want if you were fixing it: what happens, the smallest input or sequence that triggers it, and what you think the impact is. A proof of concept helps and is never required.

This is a small project, so expect a person rather than a process: an acknowledgement within a few days, and an honest answer about severity and timing rather than a promised SLA. If a report turns out to be a plain bug, it moves to the public tracker with credit.

## What Counts

This repository is a static site plus a WASM demo built from the Lumina crates. Treat as a vulnerability:

- **Anything in the published site that executes in a visitor's browser** beyond the demo itself, or that could be injected into a page.
- **A dependency of the demo** with a known advisory that reaches the shipped bundle.
- **Anything that misrepresents the project to a reader** in a way that could cause harm — a link or instruction that sends someone to the wrong place to get the software.

If the issue is in the engine or the widgets rather than the site, report it on that repository instead: [lumina](https://github.com/lumina-rs/lumina/security/advisories/new) or [lumina-ui](https://github.com/lumina-rs/lumina-ui/security/advisories/new).

Reports that don't count: broken links, prose mistakes, and rendering differences between browsers — those are ordinary issues.

## Supported Versions

Pre-1.0 and unreleased. Fixes land on `main`; there are no maintained release branches to backport to.
