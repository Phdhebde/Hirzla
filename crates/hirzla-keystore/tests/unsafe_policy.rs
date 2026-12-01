//! Rule 6 of `CLAUDE.md`, as decided by ADR 0014: the workspace denies `unsafe_code`, and
//! every crate root except `hirzla-keystore` forbids it, so no `#[allow]` can reopen it.
//!
//! Two narrow exceptions, for Android (ADR 0080, validation decisions 6 and 7), whose roots
//! deny it and allow it on one item, after a `// SAFETY:` comment, with no `unsafe` written:
//! - `apps/mobile/core`: the exported JNI entry point of the core;
//! - `apps/mobile/src-tauri`: the module holding `#[tauri::mobile_entry_point]`, whose
//!   expansion is the JNI glue of Tauri, wry and tao.
//!
//! A third one, for iOS (ADR 0090, decision 2): `apps/ios/core` denies it at its root and
//! allows it on the module `ffi` only, which exports the two C functions of `hirzla.h`; every
//! `unsafe` block there follows a `// SAFETY:` comment.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

const EXEMPT: &str = "crates/hirzla-keystore";
const FORBID: &str = "#![forbid(unsafe_code)]";
/// The Android exceptions (ADR 0080): package, then the lines that must follow the single
/// `#[allow(unsafe_code)]`.
const JNI_ENTRIES: [(&str, &[&str]); 2] = [
    (
        "apps/mobile/core",
        &[
            "#[no_mangle]",
            "pub extern \"system\" fn Java_app_hirzla_mobile_CoreService_nativeStart<'local>(",
        ],
    ),
    (
        "apps/mobile/src-tauri",
        &["mod entry {", "#[tauri::mobile_entry_point]", "fn main() {"],
    ),
];

/// The iOS exception (ADR 0090): package, its module allowed `unsafe`, the functions it exports.
const IOS_FFI: (&str, &str, [&str; 2]) = (
    "apps/ios/core",
    "src/ffi.rs",
    ["hirzla_call", "hirzla_buffer_free"],
);

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

/// Members listed in the root `Cargo.toml` (`members = [ "…", … ]`).
fn members(root: &Path) -> Vec<String> {
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let start = manifest.find("members = [").unwrap();
    let end = start + manifest[start..].find(']').unwrap();
    manifest[start..end]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Every compilation root of a package: library, binaries, tests, benches, examples.
fn crate_roots(dir: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = ["src/lib.rs", "src/main.rs"]
        .iter()
        .map(|p| dir.join(p))
        .filter(|p| p.is_file())
        .collect();
    for sub in ["src/bin", "tests", "benches", "examples"] {
        if let Ok(entries) = fs::read_dir(dir.join(sub)) {
            for e in entries {
                let p = e.unwrap().path();
                if p.extension().is_some_and(|x| x == "rs") {
                    roots.push(p);
                } else if p.join("main.rs").is_file() {
                    roots.push(p.join("main.rs"));
                }
            }
        }
    }
    roots
}

#[test]
fn workspace_denies_unsafe_code() {
    let manifest = fs::read_to_string(workspace_root().join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("unsafe_code = \"deny\""),
        "the workspace lint must be `unsafe_code = \"deny\"`"
    );
}

#[test]
fn every_crate_root_but_the_keystore_forbids_unsafe_code() {
    let root = workspace_root();
    let members = members(&root);
    assert!(members.len() >= 9, "members not found: {members:?}");
    let mut missing = Vec::new();
    for m in &members {
        if m == EXEMPT || m == IOS_FFI.0 || JNI_ENTRIES.iter().any(|(e, _)| m == e) {
            continue;
        }
        let roots = crate_roots(&root.join(m));
        assert!(!roots.is_empty(), "no crate root found in {m}");
        for r in roots {
            let text = fs::read_to_string(&r).unwrap();
            if !text.lines().any(|l| l.trim() == FORBID) {
                missing.push(r.strip_prefix(&root).unwrap().display().to_string());
            }
        }
    }
    assert!(missing.is_empty(), "missing `{FORBID}` in: {missing:?}");
}

#[test]
fn the_keystore_root_does_not_forbid_unsafe_code() {
    let lib = workspace_root().join(EXEMPT).join("src/lib.rs");
    let text = fs::read_to_string(lib).unwrap();
    assert!(
        !text.lines().any(|l| l.trim() == FORBID),
        "hirzla-keystore allows `unsafe` block by block (ADR 0014)"
    );
}

/// Every `.rs` file under `dir`, recursively.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(sources(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    out
}

#[test]
fn the_android_entries_allow_unsafe_on_one_item_only() {
    let root = workspace_root();
    let members = members(&root);
    for (entry, follow) in JNI_ENTRIES {
        assert!(members.iter().any(|m| m == entry), "{entry} not a member");
        let dir = root.join(entry);
        assert_eq!(crate_roots(&dir), vec![dir.join("src/lib.rs")], "{entry}");
        let lib = fs::read_to_string(dir.join("src/lib.rs")).unwrap();
        assert!(
            lib.lines().any(|l| l.trim() == "#![deny(unsafe_code)]"),
            "{entry} must deny `unsafe_code` at its root"
        );
        let mut allows = 0;
        for file in sources(&dir.join("src")) {
            let text = fs::read_to_string(&file).unwrap();
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            for (i, l) in lines.iter().enumerate() {
                let code = l.split("//").next().unwrap_or("");
                assert!(
                    !code.contains("unsafe {")
                        && !code.contains("unsafe fn")
                        && !code.contains("unsafe impl")
                        && !code.contains("unsafe("),
                    "no `unsafe` written in {entry}: {l}"
                );
                if code.contains("allow(unsafe_code)") {
                    allows += 1;
                    assert_eq!(*l, "#[allow(unsafe_code)]", "only an item-level allow");
                    assert!(
                        lines[..i]
                            .iter()
                            .rev()
                            .take_while(|p| p.starts_with("//"))
                            .any(|p| p.starts_with("// SAFETY:")),
                        "the allow in {entry} must follow a `// SAFETY:` comment"
                    );
                    for (k, want) in follow.iter().enumerate() {
                        assert_eq!(
                            lines.get(i + 1 + k).copied(),
                            Some(*want),
                            "the allow in {entry} covers its entry point only"
                        );
                    }
                }
            }
        }
        assert_eq!(allows, 1, "exactly one `#[allow(unsafe_code)]` in {entry}");
    }
}

/// The module allowed in the interface holds the entry point and nothing else: its body
/// ends with the function.
#[test]
fn the_interface_entry_module_holds_only_the_entry_point() {
    // A Windows checkout has CRLF line endings.
    let lib = fs::read_to_string(workspace_root().join("apps/mobile/src-tauri/src/lib.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    let start = lib.find("mod entry {").unwrap();
    let body = &lib[start..];
    let end = body.find("\n}\n").unwrap();
    let body = &body[..end];
    assert_eq!(body.matches("fn ").count(), 1, "one function in `entry`");
    assert_eq!(
        body.matches("mod ").count(),
        1,
        "no nested module in `entry`"
    );
    assert!(!body.contains("unsafe"), "no `unsafe` written in `entry`");
}

/// The comment lines just above line `i`.
fn comment_above<'a, 'b>(lines: &'b [&'a str], i: usize) -> impl Iterator<Item = &'a str> + 'b {
    lines[..i]
        .iter()
        .rev()
        .copied()
        .take_while(|p| p.starts_with("//"))
}

#[test]
fn the_ios_bridge_allows_unsafe_in_its_ffi_module_only() {
    let (package, module, exports) = IOS_FFI;
    let root = workspace_root();
    assert!(
        members(&root).iter().any(|m| m == package),
        "{package} not a member"
    );
    let dir = root.join(package);
    assert_eq!(crate_roots(&dir), vec![dir.join("src/lib.rs")], "{package}");
    let ffi = dir.join(module);
    for file in sources(&dir.join("src")) {
        let text = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let is_root = file == dir.join("src/lib.rs");
        if is_root {
            assert!(
                lines.contains(&"#![deny(unsafe_code)]"),
                "{package} must deny `unsafe_code` at its root"
            );
        }
        let mut allows = 0;
        let mut exported = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let code = l.split("//").next().unwrap_or("");
            if code.contains("allow(unsafe_code)") {
                allows += 1;
                assert!(
                    is_root,
                    "`unsafe_code` allowed outside the root of {package}"
                );
                assert_eq!(*l, "#[allow(unsafe_code)]", "only an item-level allow");
                assert_eq!(
                    lines.get(i + 1).copied(),
                    Some("mod ffi;"),
                    "the allow covers `ffi` only"
                );
                assert!(
                    comment_above(&lines, i).any(|p| p.starts_with("// SAFETY:")),
                    "the allow in {package} must follow a `// SAFETY:` comment"
                );
            }
            let writes_unsafe = code.contains("unsafe {")
                || code.contains("unsafe fn")
                || code.contains("unsafe impl")
                || code.contains("unsafe(");
            if file != ffi {
                assert!(
                    !writes_unsafe,
                    "`unsafe` outside `ffi` in {}: {l}",
                    file.display()
                );
                assert!(!code.contains("no_mangle"), "export outside `ffi`: {l}");
                continue;
            }
            if writes_unsafe {
                assert!(
                    code.contains("unsafe {"),
                    "only `unsafe` blocks in `ffi`: {l}"
                );
                // Each block follows its own comment, on the lines just above.
                assert!(
                    comment_above(&lines, i).any(|p| p.starts_with("// SAFETY:")),
                    "`unsafe` block without its `// SAFETY:` comment in `ffi`: {l}"
                );
            }
            if code.contains("#[no_mangle]") {
                let next = lines.get(i + 1).copied().unwrap_or("");
                let name = next
                    .strip_prefix("pub extern \"C\" fn ")
                    .and_then(|r| r.split('(').next())
                    .unwrap_or_else(|| panic!("an export must be `pub extern \"C\" fn`: {next}"));
                exported.push(name.to_owned());
            }
        }
        if is_root {
            assert_eq!(
                allows, 1,
                "exactly one `#[allow(unsafe_code)]` in {package}"
            );
        }
        if file == ffi {
            assert_eq!(
                exported, exports,
                "the exports of `ffi` are those of hirzla.h"
            );
        }
    }
}
