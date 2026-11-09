//! Crate dependency direction (ARCHITECTURE.md, "Crates and dependency direction").

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{assert_no_violations, workspace_root};

const CORE: &str = "nudo-core";
const SERVER: &str = "nudod";
const CLI: &str = "nudo-cli";

/// The part of `cargo metadata --format-version 1` that the rules read.
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
    #[serde(default)]
    features: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    /// `None` for a normal dependency, otherwise `"dev"` or `"build"`.
    kind: Option<String>,
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    optional: bool,
}

impl Dependency {
    fn is_dev(&self) -> bool {
        self.kind.as_deref() == Some("dev")
    }

    fn kind_name(&self) -> &str {
        self.kind.as_deref().unwrap_or("normal")
    }

    fn enables_store(&self) -> bool {
        self.features.iter().any(|f| f == "store")
    }
}

/// The workspace members and their declared dependencies, without resolving anything:
/// `--no-deps --offline` touches neither the network nor `Cargo.lock`.
fn cargo_metadata() -> Metadata {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(workspace_root())
        .output()
        .expect("running cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("parsing the output of cargo metadata")
}

/// Every breach of the dependency rules.
fn dependency_violations(metadata: &Metadata) -> Vec<String> {
    let package = |name: &str| metadata.packages.iter().find(|p| p.name == name);
    let mut violations: Vec<String> = [CORE, SERVER, CLI]
        .into_iter()
        .filter(|&name| package(name).is_none())
        .map(|name| {
            format!("the workspace has no package {name}: if it was renamed, update this test")
        })
        .collect();
    if let Some(core) = package(CORE) {
        let members = metadata.packages.iter().map(|p| p.name.as_str()).collect();
        violations.extend(core_violations(core, &members));
    }
    violations.extend(client_dependents(metadata));
    if let Some(cli) = package(CLI) {
        violations.extend(client_violations(cli));
    }
    violations
}

/// `nudo-core` depends on no other workspace crate, and keeps SQLite behind `store`.
fn core_violations(core: &Package, members: &BTreeSet<&str>) -> Vec<String> {
    let mut violations = Vec::new();
    for dep in &core.dependencies {
        if members.contains(dep.name.as_str()) {
            violations.push(format!(
                "{CORE} depends on {} ({}): it must depend on no other workspace crate",
                dep.name,
                dep.kind_name()
            ));
        }
        let sqlite = dep.name == "rusqlite" || dep.name == "refinery";
        if sqlite && !dep.is_dev() && !dep.optional {
            violations.push(format!(
                "{CORE} depends on {} without `optional = true`: SQLite stays behind the \
                 `store` feature, so that clients never link it",
                dep.name
            ));
        }
    }
    let mut default = core.features.get("default").into_iter().flatten();
    if default.any(|f| f == "store") {
        violations.push(format!(
            "{CORE} enables `store` by default: only nudod may enable it"
        ));
    }
    violations
}

/// Nothing depends on `nudo-cli`. ([`core_violations`] already covers `nudo-core`.)
fn client_dependents(metadata: &Metadata) -> Vec<String> {
    let others = metadata.packages.iter().filter(|p| p.name != CORE);
    others
        .flat_map(|p| {
            let on_cli = p.dependencies.iter().filter(|dep| dep.name == CLI);
            on_cli.map(|dep| {
                format!(
                    "{} depends on {CLI} ({}): nothing depends on the client",
                    p.name,
                    dep.kind_name()
                )
            })
        })
        .collect()
}

/// Outside dev-dependencies, `nudo-cli` has no `nudod`, no `nudo-core/store` and no tokio.
fn client_violations(cli: &Package) -> Vec<String> {
    let deps = cli.dependencies.iter().filter(|dep| !dep.is_dev());
    let mut violations: Vec<String> = deps.filter_map(client_dependency_violation).collect();
    for (feature, enables) in &cli.features {
        let store = enables
            .iter()
            .filter(|enabled| *enabled == "nudo-core/store" || *enabled == "nudo-core?/store");
        violations.extend(store.map(|enabled| {
            format!("{CLI}'s feature `{feature}` enables {enabled}: only nudod writes SQLite")
        }));
    }
    violations
}

fn client_dependency_violation(dep: &Dependency) -> Option<String> {
    let kind = dep.kind_name();
    match dep.name.as_str() {
        SERVER => Some(format!(
            "{CLI} depends on {SERVER} ({kind}): only as a dev-dependency, for the tests"
        )),
        CORE if dep.enables_store() => Some(format!(
            "{CLI} enables {CORE}/store ({kind}): only nudod writes SQLite; tests may enable \
             it in dev-dependencies"
        )),
        "tokio" => Some(format!(
            "{CLI} depends on tokio ({kind}): the client is blocking (ADR 0022); only its \
             tests may use tokio"
        )),
        _ => None,
    }
}

#[test]
fn crate_dependencies_point_inward() {
    assert_no_violations(
        "crate dependencies that break ARCHITECTURE.md",
        &dependency_violations(&cargo_metadata()),
    );
}

fn dep(name: &str, kind: Option<&str>, features: &[&str], optional: bool) -> Value {
    json!({ "name": name, "kind": kind, "features": features, "optional": optional })
}

/// The shape of today's workspace, which breaks no rule.
fn good_metadata() -> Value {
    json!({ "packages": [
        {
            "name": CORE,
            "dependencies": [
                dep("serde", None, &["derive"], false),
                dep("rusqlite", None, &[], true),
                dep("refinery", None, &[], true),
                dep("tempfile", Some("dev"), &[], false),
            ],
            "features": { "default": [], "store": ["dep:refinery", "dep:rusqlite"] },
        },
        {
            "name": SERVER,
            "dependencies": [dep(CORE, None, &["store"], false), dep("tokio", None, &[], false)],
            "features": {},
        },
        {
            "name": CLI,
            "dependencies": [
                dep(CORE, None, &[], false),
                dep(CORE, Some("dev"), &["store"], false),
                dep(SERVER, Some("dev"), &[], false),
                dep("tokio", Some("dev"), &[], false),
            ],
            "features": {},
        },
    ]})
}

/// A change to [`good_metadata`]. Its packages are 0: nudo-core, 1: nudod, 2: nudo-cli.
type Change = Box<dyn FnOnce(&mut Value)>;

/// Appends `value` to the array at the JSON `pointer`.
fn push(pointer: &'static str, value: Value) -> Change {
    Box::new(move |m| {
        m.pointer_mut(pointer)
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(value);
    })
}

/// Replaces the value at the JSON `pointer`.
fn set(pointer: &'static str, value: Value) -> Change {
    Box::new(move |m| *m.pointer_mut(pointer).unwrap() = value)
}

/// Changes that each break exactly one rule.
fn breaking_changes() -> Vec<(&'static str, Change)> {
    let (core, server, cli) = (
        "/packages/0/dependencies",
        "/packages/1/dependencies",
        "/packages/2/dependencies",
    );
    let feature = |enabled: &str| json!({ "x": [enabled] });
    vec![
        ("core -> cli", push(core, dep(CLI, Some("dev"), &[], false))),
        ("core -> nudod", push(core, dep(SERVER, None, &[], false))),
        (
            "nudod -> cli",
            push(server, dep(CLI, Some("dev"), &[], false)),
        ),
        ("cli -> nudod", push(cli, dep(SERVER, None, &[], false))),
        (
            "cli -> nudod, build",
            push(cli, dep(SERVER, Some("build"), &[], false)),
        ),
        ("cli -> tokio", push(cli, dep("tokio", None, &[], false))),
        (
            "cli -> core[store]",
            set("/packages/2/dependencies/0/features", json!(["store"])),
        ),
        (
            "cli feature with nudo-core/store",
            set("/packages/2/features", feature("nudo-core/store")),
        ),
        (
            "cli feature with nudo-core?/store",
            set("/packages/2/features", feature("nudo-core?/store")),
        ),
        (
            "store by default",
            set("/packages/0/features/default", json!(["store"])),
        ),
        (
            "rusqlite not optional",
            set("/packages/0/dependencies/1/optional", json!(false)),
        ),
        (
            "nudod missing",
            Box::new(|m: &mut Value| {
                m["packages"].as_array_mut().unwrap().remove(1);
            }),
        ),
    ]
}

#[test]
fn dependency_rules_catch_violations() {
    let parse = |metadata| dependency_violations(&serde_json::from_value(metadata).unwrap());
    assert_no_violations("the good metadata", &parse(good_metadata()));
    for (case, change) in breaking_changes() {
        let mut metadata = good_metadata();
        change(&mut metadata);
        let violations = parse(metadata);
        assert_eq!(violations.len(), 1, "{case}: {violations:#?}");
    }
}
