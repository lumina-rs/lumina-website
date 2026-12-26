use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// WebAssembly application crates deployed to `lumina-rs.org`.
pub const WASM_APPS: &[&str] = &["demo", "widgets-app", "builder-app", "trace-app"];

const MAX_NOTICE_FILE_BYTES: u64 = 256 * 1024;

const APACHE_2_0_TEXT: &str = include_str!("../../LICENSE-APACHE");

const INTER_OFL_NOTICE: &str = r#"Inter Font Family (SIL Open Font License 1.1)
https://github.com/rsms/inter

Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION AND CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE."#;

const FEATHER_MIT_NOTICE: &str = r#"Feather Icons (MIT License)
https://feathericons.com/

The MIT License (MIT)

Copyright (c) 2013-2017 Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."#;

const LUCIDE_ISC_NOTICE: &str = r#"Lucide Icons (ISC License)
https://lucide.dev/

ISC License

Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2022.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE."#;

#[derive(Debug, Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
    resolve: Option<CargoResolve>,
}

#[derive(Debug, Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    repository: Option<String>,
    authors: Vec<String>,
    manifest_path: String,
}

#[derive(Debug, Deserialize)]
struct CargoResolve {
    nodes: Vec<CargoNode>,
    root: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CargoNode {
    id: String,
    deps: Vec<CargoNodeDep>,
}

#[derive(Debug, Deserialize)]
struct CargoNodeDep {
    pkg: String,
    #[serde(default)]
    dep_kinds: Vec<CargoDepKind>,
}

#[derive(Debug, Deserialize)]
struct CargoDepKind {
    kind: Option<String>,
}

#[derive(Debug)]
struct CrateNotice {
    name: String,
    version: String,
    license: String,
    repository: Option<String>,
    authors: Vec<String>,
    apps: BTreeSet<String>,
    notice_files: Vec<(String, String)>,
}

/// Generates a combined plain-text third-party notices file covering all four
/// compiled WebAssembly applications (`demo`, `widgets-app`, `builder-app`,
/// `trace-app`), including bundled fonts/icons and verbatim crate license and
/// `NOTICE` files from the resolved `wasm32-unknown-unknown` dependency graphs.
pub fn generate_wasm_notices(site_root: &Path, out_path: &Path) -> Result<usize, String> {
    let mut crates: BTreeMap<(String, String), CrateNotice> = BTreeMap::new();

    for &app in WASM_APPS {
        let manifest = site_root.join(app).join("Cargo.toml");
        if !manifest.is_file() {
            return Err(format!("missing WASM app manifest {}", manifest.display()));
        }
        let output = Command::new("cargo")
            .args([
                "metadata",
                "--format-version",
                "1",
                "--filter-platform",
                "wasm32-unknown-unknown",
                "--locked",
                "--manifest-path",
            ])
            .arg(&manifest)
            .output()
            .map_err(|e| format!("failed to run `cargo metadata` for `{app}`: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "`cargo metadata` failed for `{app}` ({}): {}",
                output.status,
                stderr.trim()
            ));
        }

        let meta: CargoMetadata = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("failed to parse `cargo metadata` JSON for `{app}`: {e}"))?;

        collect_normal_deps(&meta, app, &mut crates)?;
    }

    let rendered = render_notices_document(&crates);
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    fs::write(out_path, rendered)
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

    Ok(crates.len())
}

fn collect_normal_deps(
    meta: &CargoMetadata,
    app_name: &str,
    out: &mut BTreeMap<(String, String), CrateNotice>,
) -> Result<(), String> {
    let resolve = meta
        .resolve
        .as_ref()
        .ok_or_else(|| format!("cargo metadata for `{app_name}` omitted `resolve`"))?;
    let root_id = resolve
        .root
        .as_deref()
        .ok_or_else(|| format!("cargo metadata for `{app_name}` has no root package"))?;

    let packages_by_id: HashMap<&str, &CargoPackage> =
        meta.packages.iter().map(|p| (p.id.as_str(), p)).collect();
    let nodes_by_id: HashMap<&str, &CargoNode> =
        resolve.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut queue: VecDeque<&str> = VecDeque::new();
    visited.insert(root_id);
    queue.push_back(root_id);

    while let Some(id) = queue.pop_front() {
        let Some(node) = nodes_by_id.get(id) else {
            continue;
        };
        for dep in &node.deps {
            let is_normal =
                dep.dep_kinds.is_empty() || dep.dep_kinds.iter().any(|k| k.kind.is_none());
            if !is_normal {
                continue;
            }
            if visited.insert(dep.pkg.as_str()) {
                queue.push_back(dep.pkg.as_str());
            }
        }
    }

    for id in visited {
        if id == root_id {
            continue;
        }
        let Some(pkg) = packages_by_id.get(id) else {
            continue;
        };
        let key = (pkg.name.clone(), pkg.version.clone());
        if let Some(existing) = out.get_mut(&key) {
            existing.apps.insert(app_name.to_string());
            continue;
        }

        let pkg_dir = Path::new(&pkg.manifest_path)
            .parent()
            .unwrap_or_else(|| Path::new(""));
        let notice_files = read_package_notice_files(pkg_dir);

        let mut apps = BTreeSet::new();
        apps.insert(app_name.to_string());

        out.insert(
            key,
            CrateNotice {
                name: pkg.name.clone(),
                version: pkg.version.clone(),
                license: pkg
                    .license
                    .clone()
                    .unwrap_or_else(|| "See crate license file".to_string()),
                repository: pkg.repository.clone(),
                authors: pkg.authors.clone(),
                apps,
                notice_files,
            },
        );
    }

    Ok(())
}

fn read_package_notice_files(pkg_dir: &Path) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(pkg_dir) else {
        return Vec::new();
    };

    let mut candidates: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if is_notice_filename(&name) {
                Some((name, path))
            } else {
                None
            }
        })
        .collect();

    candidates.sort_by(|a, b| a.0.cmp(&b.0));

    let mut files = Vec::new();
    for (name, path) in candidates {
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() > MAX_NOTICE_FILE_BYTES {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).trim().to_string();
        if !text.is_empty() {
            files.push((name, text));
        }
    }
    files
}

fn is_notice_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("license")
        || lower.starts_with("licence")
        || lower.starts_with("copying")
        || lower.starts_with("notice")
        || lower.starts_with("unlicense")
        || lower.starts_with("third_party")
}

fn render_notices_document(crates: &BTreeMap<(String, String), CrateNotice>) -> String {
    let mut out = String::new();
    out.push_str(
        "Lumina — Third-Party Software & Asset Notices\n\
         =============================================\n\n\
         This document contains third-party copyright notices and license texts for\n\
         the bundled assets and statically linked Rust crates distributed in the\n\
         interactive WebAssembly demos hosted on https://lumina-rs.org/:\n\
         - /demo/        (Lumina Surface compositor demo)\n\
         - /widgets-app/ (Lumina UI widget gallery)\n\
         - /builder-app/ (Lumina Builder web application)\n\
         - /trace-app/   (Lumina Trace Scope web viewer)\n\n\
         Lumina itself is dual-licensed under the MIT License or Apache License,\n\
         Version 2.0, at your option.\n",
    );

    out.push_str(
        "\n======================================================================\n\
         PART 1: BUNDLED FONTS AND VECTOR ICON SETS\n\
         ======================================================================\n\n",
    );
    out.push_str(INTER_OFL_NOTICE);
    out.push_str("\n\n----------------------------------------------------------------------\n\n");
    out.push_str(FEATHER_MIT_NOTICE);
    out.push_str("\n\n----------------------------------------------------------------------\n\n");
    out.push_str(LUCIDE_ISC_NOTICE);
    out.push_str(
        "\n\n----------------------------------------------------------------------\n\n\
         Google Material Icons (Apache License, Version 2.0)\n\
         https://github.com/google/material-design-icons\n\n\
         Copyright Google LLC\n\n\
         Licensed under the Apache License, Version 2.0 (the \"License\");\n\
         you may not use these files except in compliance with the License.\n\
         You may obtain a copy of the License at:\n\n\
             http://www.apache.org/licenses/LICENSE-2.0\n\n",
    );
    out.push_str(APACHE_2_0_TEXT.trim_end());
    out.push('\n');

    out.push_str(&format!(
        "\n======================================================================\n\
         PART 2: STATICALLY LINKED RUST CRATES ({} PACKAGES)\n\
         ======================================================================\n\n",
        crates.len()
    ));

    for entry in crates.values() {
        let apps: Vec<&str> = entry.apps.iter().map(String::as_str).collect();
        out.push_str(&format!(
            "- {} {} ({}) [{}]",
            entry.name,
            entry.version,
            entry.license,
            apps.join(", ")
        ));
        if let Some(ref repo) = entry.repository {
            out.push_str(&format!(" — {repo}"));
        }
        out.push('\n');
    }

    out.push_str(
        "\n======================================================================\n\
         PART 3: CRATE LICENSE AND NOTICE TEXTS\n\
         ======================================================================\n",
    );

    for entry in crates.values() {
        out.push_str(&format!(
            "\n----------------------------------------------------------------------\n\
             {} {}\n\
             License: {}\n",
            entry.name, entry.version, entry.license
        ));
        if let Some(ref repo) = entry.repository {
            out.push_str(&format!("Repository: {repo}\n"));
        }
        if !entry.authors.is_empty() {
            out.push_str(&format!("Authors: {}\n", entry.authors.join(", ")));
        }
        out.push_str("----------------------------------------------------------------------\n");

        if entry.notice_files.is_empty() {
            out.push_str("(No standalone license/notice file packaged in crate root; see Cargo metadata SPDX license above.)\n");
        } else {
            for (filename, content) in &entry.notice_files {
                out.push_str(&format!("\n--- {filename} ---\n\n{content}\n"));
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_only_normal_runtime_dependencies() {
        let sample = r#"{
            "packages": [
                {"id": "app 0.1.0", "name": "app", "version": "0.1.0", "license": "MIT", "repository": null, "authors": [], "manifest_path": "/nonexistent/app/Cargo.toml"},
                {"id": "runtime-a 1.0.0", "name": "runtime-a", "version": "1.0.0", "license": "MIT", "repository": "https://example.com/a", "authors": ["Alice"], "manifest_path": "/nonexistent/a/Cargo.toml"},
                {"id": "runtime-b 2.0.0", "name": "runtime-b", "version": "2.0.0", "license": "Apache-2.0", "repository": null, "authors": [], "manifest_path": "/nonexistent/b/Cargo.toml"},
                {"id": "build-only 0.5.0", "name": "build-only", "version": "0.5.0", "license": "MIT", "repository": null, "authors": [], "manifest_path": "/nonexistent/build/Cargo.toml"},
                {"id": "dev-only 0.3.0", "name": "dev-only", "version": "0.3.0", "license": "MIT", "repository": null, "authors": [], "manifest_path": "/nonexistent/dev/Cargo.toml"}
            ],
            "resolve": {
                "root": "app 0.1.0",
                "nodes": [
                    {
                        "id": "app 0.1.0",
                        "deps": [
                            {"pkg": "runtime-a 1.0.0", "dep_kinds": [{"kind": null}]},
                            {"pkg": "build-only 0.5.0", "dep_kinds": [{"kind": "build"}]},
                            {"pkg": "dev-only 0.3.0", "dep_kinds": [{"kind": "dev"}]}
                        ]
                    },
                    {
                        "id": "runtime-a 1.0.0",
                        "deps": [
                            {"pkg": "runtime-b 2.0.0", "dep_kinds": [{"kind": null}]}
                        ]
                    },
                    {"id": "runtime-b 2.0.0", "deps": []},
                    {"id": "build-only 0.5.0", "deps": []},
                    {"id": "dev-only 0.3.0", "deps": []}
                ]
            }
        }"#;

        let meta: CargoMetadata =
            serde_json::from_str(sample).unwrap_or_else(|e| unreachable!("valid sample json: {e}"));
        let mut crates = BTreeMap::new();
        collect_normal_deps(&meta, "demo", &mut crates)
            .unwrap_or_else(|e| unreachable!("collect deps: {e}"));

        assert!(crates.contains_key(&("runtime-a".to_string(), "1.0.0".to_string())));
        assert!(crates.contains_key(&("runtime-b".to_string(), "2.0.0".to_string())));
        assert!(!crates.contains_key(&("app".to_string(), "0.1.0".to_string())));
        assert!(!crates.contains_key(&("build-only".to_string(), "0.5.0".to_string())));
        assert!(!crates.contains_key(&("dev-only".to_string(), "0.3.0".to_string())));
    }

    #[test]
    fn discovers_license_and_notice_files_only() {
        let dir =
            std::env::temp_dir().join(format!("lumina-docgen-notices-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| unreachable!("mkdir: {e}"));
        fs::write(dir.join("LICENSE-MIT"), "MIT Copyright 2026")
            .unwrap_or_else(|e| unreachable!("write license: {e}"));
        fs::write(dir.join("NOTICE"), "Apache NOTICE text")
            .unwrap_or_else(|e| unreachable!("write notice: {e}"));
        fs::write(dir.join("README.md"), "# Ignored")
            .unwrap_or_else(|e| unreachable!("write readme: {e}"));

        let files = read_package_notice_files(&dir);
        let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, vec!["LICENSE-MIT", "NOTICE"]);

        let _ = fs::remove_dir_all(&dir);
    }
}
