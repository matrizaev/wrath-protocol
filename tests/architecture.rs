//! Structural contracts use Cargo metadata, parsed TOML, and Rust ASTs.

use std::fs;
use std::path::Path;

use cargo_metadata::{DependencyKind, MetadataCommand};
use toml::Value;

#[cfg(test)]
mod support;

const ROOT_GUARDS: &str =
    "#![forbid(unsafe_code)]\n#![cfg_attr(not(test), deny(clippy::disallowed_macros))]\n";

fn rules(source: &str, module: &[&str]) -> Vec<&'static str> {
    let module: Vec<_> = module.iter().map(|name| (*name).to_owned()).collect();
    support::inspect(source, &module, false)
        .violations
        .into_iter()
        .map(|violation| violation.rule)
        .collect()
}

fn assert_clean(source: &str, module: &[&str]) {
    let violations = rules(source, module);
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );
}

#[test]
fn production_source_obeys_architecture() {
    let failures = support::inspect_tree(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(
        failures.is_empty(),
        "architecture violations: {failures:#?}"
    );
}

#[test]
fn cargo_targets_dependencies_and_tooling_obey_architecture() {
    support::manifest::repository(Path::new(env!("CARGO_MANIFEST_DIR")));
}

#[test]
fn nested_test_predicates_cannot_change_production_representation_or_execution() {
    for source in [
        "#[cfg(test)] fn alternate() {}",
        "#[cfg(not(test))] fn alternate() {}",
        "#[cfg(any(unix, test))] use std::fmt;",
        "#[cfg_attr(unix, cfg(not(test)))] struct Alternate;",
        "struct Message { #[cfg(test)] hidden: u8 }",
        "enum Message { #[cfg(test)] Hidden }",
        "fn parser() { if cfg!(all(unix, not(test))) {} }",
        "fn parser() { #[cfg(test)] let value = 1; }",
        "fn parser() { format!(\"{}\", cfg!(not(test))); }",
        "fn parser() { vec![if cfg!(test) { 1 } else { 2 }]; }",
    ] {
        assert!(
            rules(source, &["login"]).contains(&"production-test-backdoor"),
            "{source}"
        );
    }
}

#[test]
fn test_words_in_metadata_and_literals_are_not_test_predicates() {
    for source in [
        "#[cfg(feature = \"test\")] struct Ordinary;",
        "#[cfg_attr(unix, doc = \"test\")] struct Ordinary;",
        "const TEXT: &str = \"cfg!(test) #[cfg(test)] std::net\";",
    ] {
        assert!(
            !rules(source, &["login"]).contains(&"production-test-backdoor"),
            "{source}"
        );
    }
}

#[test]
fn only_external_test_modules_receive_test_gate_exception() {
    assert_clean("#[cfg(test)] mod tests;", &["login"]);
    assert_clean("#[cfg(test)] pub(crate) mod test_support;", &["login"]);
    for source in [
        "#[cfg(test)] mod substitute;",
        "#[cfg(test)] pub mod tests;",
        "#[cfg(test)] mod tests { fn backdoor() {} }",
    ] {
        assert!(
            rules(source, &["login"]).contains(&"test-placement"),
            "{source}"
        );
    }
}

#[test]
fn inline_path_and_opaque_source_bypasses_are_rejected() {
    for (source, rule) in [
        ("mod extra {}", "module-layout"),
        ("#[path = \"alternate.rs\"] mod extra;", "module-layout"),
        (
            "#[cfg_attr(unix, path = \"alternate.rs\")] mod extra;",
            "module-layout",
        ),
        ("include!(\"generated.rs\");", "opaque-source"),
        (
            "macro_rules! alternate { () => { struct Alternate; }; }",
            "opaque-source",
        ),
    ] {
        assert!(rules(source, &["login"]).contains(&rule), "{source}");
    }
}

#[test]
fn runtime_and_reference_imports_include_aliases_and_grouped_paths() {
    for source in [
        "use std::{fmt, net::TcpStream};",
        "use std as platform; fn socket(_: platform::net::TcpStream) {}",
        "use std::thread as workers;",
        "fn socket(_: std::net::TcpStream) {}",
    ] {
        assert!(
            rules(source, &["login"]).contains(&"runtime-boundary"),
            "{source}"
        );
    }
    for source in [
        "use wow_world_messages as reference;",
        "use wrath_domain::AccountId;",
        "use serde::{Serialize, Deserialize};",
    ] {
        assert!(
            rules(source, &["login"]).contains(&"dependency-boundary"),
            "{source}"
        );
    }
    assert_clean("use std::io::Error;", &["login"]);
    assert_clean("use std::net::Ipv4Addr;", &["login"]);
    assert_clean("use std::net::{self, Ipv4Addr};", &["login"]);
}

#[test]
fn crypto_primitives_and_layer_dependencies_have_single_owners() {
    assert!(rules("use wow_srp::server::SrpProof;", &["login"]).contains(&"crypto-boundary"));
    assert_clean("use wow_srp::server::SrpProof;", &["crypto"]);
    for module in ["codec", "types", "crypto", "compression"] {
        assert!(rules("use crate::world::Opcode;", &[module]).contains(&"layer-boundary"));
    }
    assert!(
        rules(
            "use crate::crypto::HeaderCipher;",
            &["world", "messages", "movement"]
        )
        .contains(&"body-boundary")
    );
    assert_clean("use crate::crypto::HeaderCipher;", &["world", "framing"]);
    assert_clean("use crate::codec::error::ReadError;", &["types"]);
    assert_clean("use super::ReadError;", &["codec", "reader"]);
    assert!(rules("use super::world::Opcode;", &["codec"]).contains(&"layer-boundary"));
    assert!(
        rules(
            "use super::super::crypto::HeaderCipher;",
            &["world", "messages"]
        )
        .contains(&"body-boundary")
    );
}

#[test]
fn root_and_byte_engine_visibility_cannot_drift() {
    assert!(rules(&format!("{ROOT_GUARDS}pub mod application;"), &[]).contains(&"root-layout"));
    assert!(rules("pub mod reader;", &["codec"]).contains(&"codec-visibility"));
    assert!(
        rules("pub use self::reader::Reader as PacketReader;", &["codec"])
            .contains(&"codec-visibility")
    );
    assert_clean("pub use self::error::ReadError;", &["codec"]);
    assert_clean("pub(crate) struct Reader;", &["codec", "reader"]);
    assert_clean("pub(crate) fn take() {}", &["codec", "reader"]);
}

#[test]
fn production_lint_guards_and_scoped_exceptions_are_checked_as_metadata() {
    assert!(rules("pub mod codec;", &[]).contains(&"lint-guard"));
    assert_clean(&format!("{ROOT_GUARDS}pub mod codec;"), &[]);
    for source in [
        "#![allow(clippy::all)]",
        "#[expect(clippy::unwrap_used, reason = \"shortcut\")] fn bad() {}",
        "#[allow(dead_code, reason = \"placeholder\")] struct Placeholder;",
        "#[cfg_attr(unix, allow(clippy::panic))] fn bad() {}",
        "#[expect(clippy::too_many_lines)] fn large() {}",
        "#![expect(clippy::too_many_lines, reason = \"blanket\")]",
        "#[expect(clippy::too_many_lines, reason = \" \" )] fn large() {}",
    ] {
        assert!(
            rules(source, &["login"]).contains(&"lint-override"),
            "{source}"
        );
    }
    assert_clean(
        "#[expect(clippy::too_many_lines, reason = \"reviewed cohesive case\")] fn large() {}",
        &["login"],
    );
}

#[test]
fn message_child_modules_use_family_relative_semantic_names() {
    let family = &["world", "messages", "spell_cast"];
    assert_clean("mod destination_notification;", family);
    for name in [
        "cmd_auth_login",
        "cmsg_auth_login",
        "smsg_auth_login",
        "msg_auth_login",
        "CMSG_AUTH_LOGIN",
        "r#smsg_auth_login",
    ] {
        assert!(
            rules(&format!("mod {name};"), family).contains(&"message-module-name"),
            "{name}"
        );
    }
    for name in ["spell_cast_client", "destination_spell_cast_notification"] {
        assert!(
            rules(&format!("mod {name};"), family).contains(&"message-module-name"),
            "{name}"
        );
    }
    assert_clean("mod proof_client;", &["login", "messages", "reconnect"]);
}

#[test]
fn import_and_module_order_is_structural() {
    assert!(rules("struct First; use std::fmt;", &["login"]).contains(&"item-order"));
    assert!(rules("struct First; mod child;", &["login"]).contains(&"item-order"));
    assert_clean("use std::fmt; mod child; struct First;", &["login"]);
}

#[test]
fn proptest_manifest_policy_rejects_wrong_kind_version_features_and_defaults() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let metadata = MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .no_deps()
        .other_options(vec!["--offline".into(), "--locked".into()])
        .exec()
        .unwrap();
    let dependency = metadata
        .root_package()
        .unwrap()
        .dependencies
        .iter()
        .find(|dependency| dependency.name == "proptest")
        .unwrap()
        .clone();
    assert!(support::manifest::proptest_dependency_is_approved(
        &dependency
    ));

    let mut wrong_kind = dependency.clone();
    wrong_kind.kind = DependencyKind::Normal;
    assert!(!support::manifest::proptest_dependency_is_approved(
        &wrong_kind
    ));

    let mut wrong_version = dependency.clone();
    wrong_version.req = "^1.11".parse().unwrap();
    assert!(!support::manifest::proptest_dependency_is_approved(
        &wrong_version
    ));

    let mut wrong_features = dependency.clone();
    wrong_features.features = vec!["std".into(), "fork".into()];
    assert!(!support::manifest::proptest_dependency_is_approved(
        &wrong_features
    ));

    let mut defaults_enabled = dependency;
    defaults_enabled.uses_default_features = true;
    assert!(!support::manifest::proptest_dependency_is_approved(
        &defaults_enabled
    ));
}

#[test]
fn manifest_mutations_cannot_weaken_lints_or_assertion_policy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest_source = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let manifest: Value = toml::from_str(&manifest_source).unwrap();
    let clippy_source = fs::read_to_string(root.join("clippy.toml")).unwrap();
    let clippy: Value = toml::from_str(&clippy_source).unwrap();
    let violations = support::manifest::lint_policy(&manifest, &clippy);
    assert!(
        violations.is_empty(),
        "lint policy violations: {violations:?}"
    );
    let mut weakened = manifest.clone();
    weakened
        .get_mut("lints")
        .unwrap()
        .get_mut("clippy")
        .unwrap()
        .as_table_mut()
        .unwrap()
        .insert("unwrap_used".into(), Value::String("allow".into()));
    assert!(
        support::manifest::lint_policy(&weakened, &clippy)
            .iter()
            .any(|violation| violation.rule == "manifest-lints")
    );
    let mut weakened = clippy;
    weakened.as_table_mut().unwrap().remove("disallowed-macros");
    assert!(
        support::manifest::lint_policy(&manifest, &weakened)
            .iter()
            .any(|violation| violation.rule == "assertion-policy")
    );
}
