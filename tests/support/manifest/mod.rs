use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::slice;

use cargo_metadata::{Dependency, DependencyKind, MetadataCommand, Package, Source};
use toml::Value;

use super::Violation;

pub(crate) const GUARDED_LINTS: &[&str] = &[
    "all",
    "pedantic",
    "warnings",
    "unused",
    "dead_code",
    "unsafe_code",
    "unreachable_pub",
    "unused_imports",
    "unused_must_use",
    "unused_qualifications",
    "missing_docs",
    "missing_debug_implementations",
    "redundant_clone",
    "let_underscore_must_use",
    "self_named_module_files",
    "wildcard_imports",
    "disallowed_macros",
    "unwrap_used",
    "expect_used",
    "panic",
    "indexing_slicing",
    "arithmetic_side_effects",
    "cast_possible_truncation",
    "cast_sign_loss",
    "cast_possible_wrap",
    "allow_attributes_without_reason",
    "undocumented_unsafe_blocks",
    "dbg_macro",
    "todo",
    "unimplemented",
    "print_stdout",
    "print_stderr",
    "correctness",
    "suspicious",
    "style",
    "complexity",
    "perf",
    "restriction",
];

const RUST_LINTS: &[(&str, &str)] = &[
    ("unsafe_code", "forbid"),
    ("unreachable_pub", "deny"),
    ("unused_imports", "deny"),
    ("unused_must_use", "deny"),
    ("unused_qualifications", "deny"),
    ("missing_docs", "deny"),
    ("missing_debug_implementations", "deny"),
];

const CLIPPY_LINTS: &[(&str, &str)] = &[
    ("all", "deny"),
    ("pedantic", "deny"),
    ("redundant_clone", "deny"),
    ("let_underscore_must_use", "deny"),
    ("self_named_module_files", "forbid"),
    ("wildcard_imports", "deny"),
    ("disallowed_macros", "allow"),
    ("unwrap_used", "deny"),
    ("expect_used", "deny"),
    ("panic", "deny"),
    ("indexing_slicing", "deny"),
    ("arithmetic_side_effects", "deny"),
    ("cast_possible_truncation", "deny"),
    ("cast_sign_loss", "deny"),
    ("cast_possible_wrap", "deny"),
    ("allow_attributes_without_reason", "deny"),
    ("undocumented_unsafe_blocks", "deny"),
    ("dbg_macro", "deny"),
    ("todo", "deny"),
    ("unimplemented", "deny"),
    ("print_stdout", "deny"),
    ("print_stderr", "deny"),
];

fn level(value: &Value) -> Option<&str> {
    value
        .as_str()
        .or_else(|| value.get("level").and_then(Value::as_str))
}

pub(crate) fn proptest_dependency_is_approved(dependency: &Dependency) -> bool {
    dependency.name == "proptest"
        && dependency.kind == DependencyKind::Development
        && dependency.req.to_string() == "^1.12"
        && !dependency.uses_default_features
        && dependency
            .features
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            == BTreeSet::from(["std"])
        && dependency.source.as_ref().is_some_and(Source::is_crates_io)
        && dependency.registry.is_none()
        && dependency.path.is_none()
        && dependency.rename.is_none()
        && dependency.target.is_none()
        && !dependency.optional
}

pub(crate) fn lint_policy(manifest: &Value, clippy: &Value) -> Vec<Violation> {
    let mut failures = Vec::new();
    for (group, expected) in [("rust", RUST_LINTS), ("clippy", CLIPPY_LINTS)] {
        let table = manifest.get("lints").and_then(|lints| lints.get(group));
        for (name, expected_level) in expected {
            let actual = table.and_then(|table| table.get(name)).and_then(level);
            if actual != Some(*expected_level) {
                failures.push(Violation {
                    rule: "manifest-lints",
                    detail: format!("{group}::{name}: expected {expected_level}, got {actual:?}"),
                });
            }
        }
        if let Some(table) = table.and_then(Value::as_table) {
            for (name, value) in table {
                if !expected.iter().any(|(expected, _)| expected == name)
                    && !matches!(level(value), Some("deny" | "forbid"))
                {
                    failures.push(Violation {
                        rule: "manifest-lints",
                        detail: format!("unapproved relaxed {group}::{name}"),
                    });
                }
            }
        }
    }
    for name in ["all", "pedantic"] {
        if manifest
            .get("lints")
            .and_then(|lints| lints.get("clippy"))
            .and_then(|table| table.get(name))
            .and_then(|value| value.get("priority"))
            .and_then(Value::as_integer)
            != Some(-1)
        {
            failures.push(Violation {
                rule: "manifest-lints",
                detail: format!("clippy::{name} group priority must remain -1"),
            });
        }
    }
    let mut actual_macros = BTreeSet::new();
    if let Some(macros) = clippy.get("disallowed-macros").and_then(Value::as_array) {
        for entry in macros {
            if let Some(path) = entry.get("path").and_then(Value::as_str) {
                actual_macros.insert(path);
            }
        }
    }
    for name in [
        "assert",
        "assert_eq",
        "assert_ne",
        "debug_assert",
        "debug_assert_eq",
        "debug_assert_ne",
    ] {
        let path = format!("std::{name}");
        if !actual_macros.contains(path.as_str()) {
            failures.push(Violation {
                rule: "assertion-policy",
                detail: path,
            });
        }
    }
    for name in [
        "allow-unwrap-in-tests",
        "allow-expect-in-tests",
        "allow-panic-in-tests",
        "allow-indexing-slicing-in-tests",
        "allow-dbg-in-tests",
        "allow-print-in-tests",
    ] {
        if clippy.get(name).and_then(Value::as_bool) != Some(true) {
            failures.push(Violation {
                rule: "test-lint-policy",
                detail: name.into(),
            });
        }
    }
    failures
}

fn targets(package: &Package, root: &Path) {
    let libraries: Vec<_> = package
        .targets
        .iter()
        .filter(|target| target.is_lib())
        .collect();
    assert_eq!(libraries.len(), 1, "one public library crate");
    for target in &package.targets {
        assert!(
            target.required_features.is_empty(),
            "checks must not be feature-hidden"
        );
        if target.is_lib() {
            assert_eq!(target.src_path.as_std_path(), root.join("src/lib.rs"));
            assert!(
                target.doctest && target.test && target.doc,
                "library quality targets enabled"
            );
        } else {
            assert!(target.is_test(), "new target kinds need approved scope");
            assert!(
                target
                    .src_path
                    .as_std_path()
                    .starts_with(root.join("tests"))
            );
            assert!(target.test, "integration tests must run by default");
        }
    }
}

fn dependencies(package: &Package) {
    let mut normal = BTreeSet::new();
    let mut development = BTreeSet::new();
    for dependency in &package.dependencies {
        assert!(dependency.path.is_none() && dependency.registry.is_none());
        assert!(dependency.source.as_ref().is_some_and(Source::is_crates_io));
        assert!(dependency.rename.is_none() && dependency.target.is_none() && !dependency.optional);
        match dependency.kind {
            DependencyKind::Normal => {
                normal.insert(dependency.name.as_str());
                match dependency.name.as_str() {
                    "flate2" => {
                        assert_eq!(dependency.req.to_string(), "^1");
                        assert!(!dependency.uses_default_features);
                        assert_eq!(
                            dependency
                                .features
                                .iter()
                                .map(String::as_str)
                                .collect::<BTreeSet<_>>(),
                            BTreeSet::from(["rust_backend"])
                        );
                    }
                    "thiserror" => {
                        assert_eq!(dependency.req.to_string(), "^2");
                    }
                    "wow_srp" => {
                        assert_eq!(dependency.req.to_string(), "^0.7");
                        assert!(!dependency.uses_default_features);
                        assert_eq!(
                            dependency
                                .features
                                .iter()
                                .map(String::as_str)
                                .collect::<BTreeSet<_>>(),
                            BTreeSet::from(["srp-default-math", "wrath-header"])
                        );
                    }
                    other => panic!("unreviewed production dependency: {other}"),
                }
            }
            DependencyKind::Development => {
                development.insert(dependency.name.as_str());
                if dependency.name == "proptest" {
                    assert!(proptest_dependency_is_approved(dependency));
                }
            }
            _ => panic!("build/unknown dependencies need explicit approval"),
        }
    }
    assert_eq!(normal, BTreeSet::from(["flate2", "thiserror", "wow_srp"]));
    assert_eq!(
        development,
        BTreeSet::from(["cargo_metadata", "proptest", "syn", "toml"])
    );
}

pub(crate) fn repository(root: &Path) {
    let metadata = MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .no_deps()
        .other_options(vec!["--offline".into(), "--locked".into()])
        .exec()
        .expect("Cargo metadata must be available offline after Cargo builds tests");
    let package = metadata.root_package().unwrap();
    assert_eq!(package.name.as_str(), "wrath-protocol");
    assert_eq!(
        metadata.workspace_members.as_slice(),
        slice::from_ref(&package.id)
    );
    assert!(
        package.features.is_empty(),
        "features need approved contract and matrix"
    );
    assert!(
        !root.join("build.rs").exists(),
        "no build-time source generator"
    );
    targets(package, root);
    dependencies(package);
    let manifest_source = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let manifest: Value = toml::from_str(&manifest_source).unwrap();
    let clippy_source = fs::read_to_string(root.join("clippy.toml")).unwrap();
    let clippy: Value = toml::from_str(&clippy_source).unwrap();
    let failures = lint_policy(&manifest, &clippy);
    assert!(failures.is_empty(), "lint policy violations: {failures:#?}");
    let rustfmt_source = fs::read_to_string(root.join("rustfmt.toml")).unwrap();
    let rustfmt: Value = toml::from_str(&rustfmt_source).unwrap();
    assert_eq!(
        rustfmt.get("group_imports").and_then(Value::as_str),
        Some("StdExternalCrate")
    );
    assert_eq!(
        rustfmt.get("reorder_imports").and_then(Value::as_bool),
        Some(true)
    );
}
