//! What the web view may load and do, checked on the files themselves, for the desktop
//! interface and for the Android one (`apps/mobile`): the brand assets are the ones of
//! `brand/`, the content security policy stays strict, nothing remote is referenced, and the
//! window may call only the application's commands.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

fn desktop() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn repo() -> PathBuf {
    desktop().parent().unwrap().parent().unwrap().to_path_buf()
}

fn mobile() -> PathBuf {
    repo().join("apps/mobile")
}

/// The applications whose web view these rules hold for: each has `ui/` and `src-tauri/`.
fn applications() -> [PathBuf; 2] {
    [desktop(), mobile()]
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

#[test]
fn brand_assets_are_copies_of_brand() {
    for app in applications() {
        let ui = app.join("ui");
        assert_eq!(
            fs::read(ui.join("css/tokens.css")).unwrap(),
            fs::read(repo().join("brand/tokens.css")).unwrap(),
            "{}: ui/css/tokens.css must be a copy of brand/tokens.css",
            app.display()
        );
        for logo in [
            "hirzla-symbole-fond-clair.svg",
            "hirzla-symbole-fond-sombre.svg",
        ] {
            assert_eq!(
                fs::read(ui.join("img").join(logo)).unwrap(),
                fs::read(repo().join("brand/logo").join(logo)).unwrap(),
                "{}: {logo}",
                app.display()
            );
        }
    }
}

#[test]
fn both_interfaces_share_their_common_modules() {
    // One module of languages, each interface bringing its own catalogs, and one screen of the
    // organisation (ADR 0086).
    for file in ["js/i18n.js", "js/organisation.js", "css/organisation.css"] {
        assert_eq!(
            fs::read(mobile().join("ui").join(file)).unwrap(),
            fs::read(desktop().join("ui").join(file)).unwrap(),
            "apps/mobile/ui/{file} must be a copy of apps/desktop/ui/{file}"
        );
    }
}

#[test]
fn the_interface_references_nothing_remote_and_runs_no_inline_code() {
    let mut all = Vec::new();
    for app in applications() {
        files(&app.join("ui"), &mut all);
    }
    for p in all {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !["html", "css", "js", "svg"].contains(&ext) {
            continue;
        }
        let text = fs::read_to_string(&p).unwrap();
        // The SVG namespace is an identifier, not a resource: as an attribute in markup, or as
        // the argument of `createElementNS` in a script (the TOTP ring, ADR 0078).
        let text = text
            .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
            .replace("\"http://www.w3.org/2000/svg\"", "");
        for forbidden in [
            "http://",
            "https://",
            "//cdn",
            "fetch(",
            "XMLHttpRequest",
            "WebSocket",
            "innerHTML",
            "eval(",
            "new Function",
        ] {
            assert!(
                !text.contains(forbidden),
                "{} contains {forbidden:?}",
                p.display()
            );
        }
        if ext == "html" {
            for forbidden in [" style=", " onclick=", " onload=", "<script>"] {
                assert!(
                    !text.contains(forbidden),
                    "{} contains {forbidden:?}",
                    p.display()
                );
            }
        }
    }
}

#[test]
fn content_security_policy_is_strict() {
    for app in applications() {
        content_security_policy_is_strict_in(&app);
    }
    let conf: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(desktop().join("src-tauri/tauri.conf.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(conf["mainBinaryName"], "hirzla-desktop");
}

fn content_security_policy_is_strict_in(app: &Path) {
    let conf: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(app.join("src-tauri/tauri.conf.json")).unwrap())
            .unwrap();
    let csp = &conf["app"]["security"]["csp"];
    assert_eq!(csp["default-src"], "'none'");
    for (directive, value) in csp.as_object().unwrap() {
        let v = value.as_str().unwrap();
        for forbidden in [
            "unsafe-inline",
            "unsafe-eval",
            "http:",
            "https:",
            "*",
            "data:",
            "blob:",
        ] {
            assert!(
                !v.contains(forbidden)
                    || (directive == "connect-src" && v == "ipc: http://ipc.localhost"),
                "{directive} allows {forbidden}"
            );
        }
    }
    assert_eq!(csp["connect-src"], "ipc: http://ipc.localhost");
    assert_eq!(conf["app"]["security"]["freezePrototype"], true);
    assert_eq!(
        conf["app"]["security"]["dangerousDisableAssetCspModification"],
        false
    );
    assert_eq!(conf["app"]["windows"][0]["devtools"], false);
    assert!(
        conf["build"].get("devUrl").is_none(),
        "{}: no development server",
        app.display()
    );
}

#[test]
fn the_window_may_call_only_the_application_commands() {
    for app in applications() {
        let cap: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(app.join("src-tauri/capabilities/main.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(cap["local"], true);
        assert!(cap.get("remote").is_none());
        for p in cap["permissions"].as_array().unwrap() {
            let p = p.as_str().unwrap();
            assert!(
                p.starts_with("allow-") && !p.contains(':'),
                "{}: {p}: only the application's own commands, no plugin or core permission",
                app.display()
            );
        }
    }
}

/// Text between double quotes, one entry per quoted word.
fn quoted(text: &str) -> Vec<String> {
    text.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_command_the_interface_calls_is_declared_allowed_and_registered() {
    // A command missing from the build manifest or the capability is refused by Tauri at run
    // time with a bare string, which the interface can only show as an unexpected error.
    let api = fs::read_to_string(desktop().join("ui/js/api.js")).unwrap();
    let called: Vec<String> = api
        .split("call(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_owned())
        .collect();
    assert!(called.len() > 50, "the parser found too few commands");

    let build = fs::read_to_string(desktop().join("src-tauri/build.rs")).unwrap();
    let list = build
        .split("const COMMANDS: &[&str] = &[")
        .nth(1)
        .unwrap()
        .split("];")
        .next()
        .unwrap();
    let declared = quoted(list);

    let cap: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(desktop().join("src-tauri/capabilities/main.json")).unwrap(),
    )
    .unwrap();
    let allowed: Vec<String> = cap["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            p.as_str()
                .unwrap()
                .trim_start_matches("allow-")
                .replace('-', "_")
        })
        .collect();

    let mut sources = Vec::new();
    files(&desktop().join("src-tauri/src"), &mut sources);
    let rust: String = sources
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    let handler = rust
        .split("generate_handler![")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let registered: Vec<&str> = handler
        .split(',')
        .map(|s| s.trim().rsplit("::").next().unwrap())
        .filter(|s| !s.is_empty())
        .collect();

    for c in &called {
        assert!(
            declared.contains(c),
            "{c}: missing from COMMANDS in build.rs"
        );
        assert!(
            allowed.contains(c),
            "{c}: missing from capabilities/main.json"
        );
        assert!(
            registered.contains(&c.as_str()),
            "{c}: missing from generate_handler!"
        );
    }
    for c in &declared {
        assert!(allowed.contains(c), "{c}: declared but not allowed");
    }
}

#[test]
fn the_executable_name_is_in_the_core_allow_list() {
    assert!(hirzla_core::auth::DEFAULT_CLIENTS.contains(&"hirzla-desktop"));
    let exe = Path::new(env!("CARGO_BIN_EXE_hirzla-desktop"));
    assert_eq!(exe.file_stem().unwrap(), "hirzla-desktop");
}

/// ADR 0105 § 5: the system shortcut stays in this application, and its `unsafe` with it.
/// The core, which holds the keys, never links `global-hotkey`.
#[test]
fn the_core_never_links_the_system_shortcut() {
    let lock = fs::read_to_string(repo().join("Cargo.lock")).unwrap();
    // Name of each package, and the names of what it depends on (every version together).
    let mut graph: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for package in lock.split("[[package]]").skip(1) {
        let name = quoted(package).swap_remove(0);
        let needs = package
            .split("dependencies = [")
            .nth(1)
            .map(|d| quoted(d.split(']').next().unwrap()))
            .unwrap_or_default();
        graph.entry(name).or_default().extend(
            needs
                .iter()
                .map(|d| d.split(' ').next().unwrap().to_owned()),
        );
    }
    let reached = |from: &str| {
        let mut seen = std::collections::BTreeSet::from([from.to_owned()]);
        let mut left = vec![from.to_owned()];
        while let Some(next) = left.pop() {
            for d in &graph[&next] {
                if seen.insert(d.clone()) {
                    left.push(d.clone());
                }
            }
        }
        seen
    };
    assert!(reached("hirzla-desktop").contains("global-hotkey"));
    for crate_name in ["hirzla-core", "hirzla-cli", "hirzla-native-host"] {
        let seen = reached(crate_name);
        assert!(seen.len() > 20, "the parser found too few dependencies");
        assert!(!seen.contains("global-hotkey"), "{crate_name}");
    }
    // Never through the Tauri plugin, whose commands the web view could call.
    assert!(!graph.contains_key("tauri-plugin-global-shortcut"));
}
