use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{AttrStyle, Attribute, Expr, Item, ItemMod, Meta, Token, UseTree, Visibility};

pub(crate) mod manifest;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Violation {
    pub(crate) rule: &'static str,
    pub(crate) detail: String,
}

#[derive(Debug)]
pub(crate) struct SourceReport {
    pub(crate) violations: Vec<Violation>,
    pub(crate) modules: Vec<(String, bool)>,
}

fn metas(list: &syn::MetaList) -> Vec<Meta> {
    Punctuated::<Meta, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .expect("architecture attribute must have parseable metadata")
        .into_iter()
        .collect()
}

fn contains_test(meta: &Meta) -> bool {
    match meta {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) => metas(list).iter().any(contains_test),
        Meta::NameValue(_) => false,
    }
}

fn contains_path_override(meta: &Meta) -> bool {
    match meta {
        Meta::Path(path) => path.is_ident("path"),
        Meta::NameValue(value) => value.path.is_ident("path"),
        Meta::List(list) if list.path.is_ident("cfg_attr") => {
            metas(list).iter().skip(1).any(contains_path_override)
        }
        Meta::List(_) => false,
    }
}

fn exact_test_gate(attr: &Attribute) -> bool {
    matches!(&attr.meta, Meta::List(list) if list.path.is_ident("cfg")
        && matches!(metas(list).as_slice(), [Meta::Path(path)] if path.is_ident("test")))
}

fn message_family(module: &[String]) -> Option<&str> {
    module
        .windows(3)
        .find(|segments| segments.get(1).is_some_and(|name| name == "messages"))
        .and_then(|segments| segments.get(2))
        .map(String::as_str)
}

fn repeats_family_name(name: &str, family: &str) -> bool {
    let name = name.trim_start_matches("r#").to_ascii_lowercase();
    let family = family.to_ascii_lowercase();
    let name_segments: Vec<_> = name.split('_').collect();
    let family_segments: Vec<_> = family.split('_').collect();
    name_segments
        .windows(family_segments.len())
        .any(|segments| segments == family_segments)
}

fn message_module_name_violation(name: &str, family: &str) -> Option<&'static str> {
    let normalized = name.trim_start_matches("r#").to_ascii_lowercase();
    if ["cmd_", "cmsg_", "smsg_", "msg_"]
        .iter()
        .any(|prefix| normalized.starts_with(prefix))
    {
        Some("child module repeats native opcode prefix")
    } else if repeats_family_name(name, family) {
        Some("child module repeats owning message family")
    } else {
        None
    }
}

fn root_macro_guard(attr: &Attribute) -> bool {
    if !matches!(attr.style, AttrStyle::Inner(_)) {
        return false;
    }
    let Meta::List(list) = &attr.meta else {
        return false;
    };
    if !list.path.is_ident("cfg_attr") {
        return false;
    }
    let arguments = metas(list);
    let [Meta::List(condition), Meta::List(policy)] = arguments.as_slice() else {
        return false;
    };
    condition.path.is_ident("not")
        && matches!(metas(condition).as_slice(), [Meta::Path(path)] if path.is_ident("test"))
        && policy.path.is_ident("deny")
        && matches!(metas(policy).as_slice(), [Meta::Path(path)] if path.segments.iter()
            .map(|segment| segment.ident.to_string()).collect::<Vec<_>>()
            == ["clippy", "disallowed_macros"])
}

fn unsafe_guard(attr: &Attribute) -> bool {
    matches!(&attr.meta, Meta::List(list) if list.path.is_ident("forbid")
        && matches!(metas(list).as_slice(), [Meta::Path(path)] if path.is_ident("unsafe_code")))
}

fn lint_override(meta: &Meta) -> bool {
    let Meta::List(list) = meta else {
        return false;
    };
    if list.path.is_ident("cfg_attr") {
        return metas(list).iter().skip(1).any(lint_override);
    }
    list.path.is_ident("allow") || list.path.is_ident("warn") || list.path.is_ident("expect")
}

fn justified_expect(meta: &Meta) -> bool {
    let Meta::List(list) = meta else {
        return false;
    };
    if !list.path.is_ident("expect") {
        return false;
    }
    let arguments = metas(list);
    let reason = arguments.iter().any(|argument| {
        matches!(argument, Meta::NameValue(value) if value.path.is_ident("reason")
            && matches!(&value.value, Expr::Lit(literal)
                if matches!(&literal.lit, syn::Lit::Str(text) if !text.value().trim().is_empty())))
    });
    reason
        && arguments.iter().all(|argument| match argument {
            Meta::NameValue(value) => value.path.is_ident("reason"),
            Meta::Path(path) => !path.segments.iter().any(|segment| {
                manifest::GUARDED_LINTS.contains(&segment.ident.to_string().as_str())
            }),
            Meta::List(_) => false,
        })
}

fn use_paths(tree: &UseTree, prefix: &[String], paths: &mut Vec<(Vec<String>, String)>) {
    match tree {
        UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.to_string());
            use_paths(&path.tree, &next, paths);
        }
        UseTree::Name(name) => {
            let mut next = prefix.to_vec();
            if name.ident != "self" {
                next.push(name.ident.to_string());
            }
            let alias = if name.ident == "self" {
                prefix.last().cloned().unwrap_or_else(|| "self".into())
            } else {
                name.ident.to_string()
            };
            paths.push((next, alias));
        }
        UseTree::Rename(rename) => {
            let mut next = prefix.to_vec();
            if rename.ident != "self" {
                next.push(rename.ident.to_string());
            }
            paths.push((next, rename.rename.to_string()));
        }
        UseTree::Glob(_) => paths.push((prefix.to_vec(), "*".into())),
        UseTree::Group(group) => {
            for item in &group.items {
                use_paths(item, prefix, paths);
            }
        }
    }
}

#[derive(Default)]
struct Imports {
    aliases: BTreeMap<String, Vec<String>>,
}

impl<'ast> Visit<'ast> for Imports {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        use_paths(&item.tree, &[], &mut paths);
        for (path, name) in paths {
            self.aliases.insert(name, path);
        }
    }
}

struct SourceGuard<'a> {
    module: &'a [String],
    test_source: bool,
    aliases: BTreeMap<String, Vec<String>>,
    report: SourceReport,
}

impl SourceGuard<'_> {
    fn fail(&mut self, rule: &'static str, detail: impl Into<String>) {
        self.report.violations.push(Violation {
            rule,
            detail: detail.into(),
        });
    }

    fn resolve_path(&self, path: &[String]) -> Vec<String> {
        let mut resolved = path.to_vec();
        let mut seen = BTreeSet::new();
        while let Some(first) = resolved.first() {
            if !seen.insert(first.clone()) {
                break;
            }
            let Some(alias) = self.aliases.get(first) else {
                break;
            };
            let mut next = alias.clone();
            next.extend(resolved.iter().skip(1).cloned());
            resolved = next;
        }
        if resolved
            .first()
            .is_some_and(|part| part == "self" || part == "super")
        {
            let mut scope = self.module.to_vec();
            let mut skipped: usize = 0;
            for part in &resolved {
                if part == "self" && skipped == 0 {
                    skipped = skipped.saturating_add(1);
                } else if part == "super" {
                    scope.truncate(scope.len().saturating_sub(1));
                    skipped = skipped.saturating_add(1);
                } else {
                    break;
                }
            }
            let mut absolute = vec!["crate".to_owned()];
            absolute.extend(scope);
            absolute.extend(resolved.into_iter().skip(skipped));
            resolved = absolute;
        }
        resolved
    }

    fn check_path(&mut self, path: &[String]) {
        if self.test_source {
            return;
        }
        let resolved = self.resolve_path(path);
        let Some(first) = resolved.first().map(String::as_str) else {
            return;
        };
        if first == "std"
            && (resolved
                .get(1)
                .is_some_and(|name| ["fs", "process", "thread", "env"].contains(&name.as_str()))
                || (resolved.get(1).is_some_and(|name| name == "net")
                    && resolved.iter().skip(2).any(|name| {
                        [
                            "TcpStream",
                            "TcpListener",
                            "UdpSocket",
                            "ToSocketAddrs",
                            "Shutdown",
                        ]
                        .contains(&name.as_str())
                    })))
        {
            self.fail("runtime-boundary", resolved.join("::"));
        }
        if [
            "tokio",
            "async_std",
            "serde",
            "serde_json",
            "tracing",
            "log",
            "rusqlite",
            "wrath_domain",
            "rustshire",
            "wow_world_messages",
            "wow_login_messages",
            "wow_world_base",
        ]
        .contains(&first)
        {
            self.fail("dependency-boundary", resolved.join("::"));
        }
        let family = self.module.first().map(String::as_str);
        if first == "wow_srp" && family != Some("crypto") {
            self.fail("crypto-boundary", resolved.join("::"));
        }
        if first != "crate" {
            return;
        }
        let target = resolved.get(1).map(String::as_str);
        let allowed = match family {
            Some("codec") => matches!(target, Some("codec")),
            Some("types" | "crypto" | "compression") => {
                target == family || matches!(target, Some("codec" | "types"))
            }
            Some("login") => matches!(target, Some("login" | "codec" | "types")),
            Some("world") => matches!(
                target,
                Some("world" | "codec" | "types" | "crypto" | "compression")
            ),
            _ => true,
        };
        if !allowed {
            self.fail("layer-boundary", resolved.join("::"));
        }
        if self.module.iter().any(|name| name == "messages")
            && resolved
                .iter()
                .any(|name| ["framing", "crypto", "compression"].contains(&name.as_str()))
        {
            self.fail("body-boundary", resolved.join("::"));
        }
    }
}

impl<'ast> Visit<'ast> for SourceGuard<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        if contains_path_override(&attr.meta) {
            self.fail("module-layout", "#[path] is forbidden");
        }
        if !self.test_source {
            if (attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
                && contains_test(&attr.meta)
                && !(self.module.is_empty() && root_macro_guard(attr))
            {
                self.fail(
                    "production-test-backdoor",
                    "test predicate on production item",
                );
            }
            if lint_override(&attr.meta)
                && (matches!(attr.style, AttrStyle::Inner(_)) || !justified_expect(&attr.meta))
            {
                self.fail("lint-override", "unapproved or unjustified lint override");
            }
            if attr.path().is_ident("test") {
                self.fail("test-placement", "test function in production source");
            }
        }
        // Attribute metadata is checked above, not visited as Rust expression paths.
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        let name = item.ident.to_string();
        let test_module = item.attrs.iter().any(exact_test_gate);
        if let Some(family) = message_family(self.module)
            && let Some(reason) = message_module_name_violation(&name, family)
        {
            self.fail("message-module-name", format!("{name}: {reason}"));
        }
        if item.content.is_some() {
            self.fail("module-layout", format!("inline module {name}"));
        }
        if test_module && !self.test_source {
            if !["tests", "test_support"].contains(&name.as_str())
                || !matches!(item.vis, Visibility::Inherited | Visibility::Restricted(_))
                || item.content.is_some()
            {
                self.fail("test-placement", format!("invalid test module {name}"));
            }
            for attr in &item.attrs {
                if !exact_test_gate(attr) {
                    self.visit_attribute(attr);
                }
            }
        } else {
            for attr in &item.attrs {
                self.visit_attribute(attr);
            }
        }
        if self.module.is_empty()
            && !test_module
            && !["codec", "types", "login", "world", "crypto", "compression"]
                .contains(&name.as_str())
        {
            self.fail("root-layout", format!("unapproved root module {name}"));
        }
        if self.module.first().is_some_and(|family| family == "codec")
            && matches!(item.vis, Visibility::Public(_))
        {
            self.fail(
                "codec-visibility",
                format!("public codec implementation module {name}"),
            );
        }
        self.report.modules.push((name, test_module));
        if let Some((_, items)) = &item.content {
            for item in items {
                self.visit_item(item);
            }
        }
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        use_paths(&item.tree, &[], &mut paths);
        for (path, _) in paths {
            self.check_path(&path);
            if matches!(item.vis, Visibility::Public(_))
                && path
                    .iter()
                    .any(|part| ["reader", "writer"].contains(&part.as_str()))
            {
                self.fail("codec-visibility", "public byte-engine re-export");
            }
        }
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
    }

    // Restricted visibility is checked by rustc, not treated as an import path.
    fn visit_visibility(&mut self, _: &'ast Visibility) {}

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.check_path(
            &path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect::<Vec<_>>(),
        );
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if !self.test_source {
            if mac.path.is_ident("cfg") {
                let condition = syn::parse2::<Meta>(mac.tokens.clone())
                    .expect("cfg! must contain parseable metadata");
                if contains_test(&condition) {
                    self.fail(
                        "production-test-backdoor",
                        "cfg!(test) in production expression",
                    );
                }
            }
            let name = mac
                .path
                .segments
                .last()
                .map(|segment| segment.ident.to_string());
            if name.as_deref().is_some_and(|name| {
                ["include", "include_str", "include_bytes", "macro_rules"].contains(&name)
            }) {
                self.fail(
                    "opaque-source",
                    "source inclusion/local macro needs explicit review",
                );
            }
        }
        visit::visit_macro(self, mac);
        // Standard expression-list macros can contain nested cfg! or runtime paths.
        // Other token grammars and proc-macro expansions still require manual review.
        if let Ok(expressions) =
            Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone())
        {
            for expression in &expressions {
                self.visit_expr(expression);
            }
        }
    }
}

pub(crate) fn inspect(source: &str, module: &[String], test_source: bool) -> SourceReport {
    let file = syn::parse_file(source).expect("source fixture must be valid Rust syntax");
    let mut imports = Imports::default();
    imports.visit_file(&file);
    let mut guard = SourceGuard {
        module,
        test_source,
        aliases: imports.aliases,
        report: SourceReport {
            violations: Vec::new(),
            modules: Vec::new(),
        },
    };
    if module.is_empty() && !test_source {
        if !file.attrs.iter().any(root_macro_guard) {
            guard.fail("lint-guard", "missing production assertion-macro guard");
        }
        if !file.attrs.iter().any(unsafe_guard) {
            guard.fail("lint-guard", "missing unsafe_code forbid guard");
        }
    }
    let mut definitions_seen = false;
    let mut declarations_seen = false;
    for item in &file.items {
        match item {
            Item::Use(_) | Item::ExternCrate(_) if declarations_seen || definitions_seen => {
                guard.fail(
                    "item-order",
                    "import after module declaration or definition",
                );
            }
            Item::Mod(_) => {
                if definitions_seen {
                    guard.fail("item-order", "module declaration after definition");
                }
                declarations_seen = true;
            }
            Item::Use(_) | Item::ExternCrate(_) => {}
            _ => definitions_seen = true,
        }
    }
    guard.visit_file(&file);
    guard.report
}

fn walk(
    path: &Path,
    module: &[String],
    test_source: bool,
    visited: &mut BTreeSet<PathBuf>,
    failures: &mut Vec<String>,
) {
    assert!(
        visited.insert(path.to_path_buf()),
        "module visited twice: {}",
        path.display()
    );
    let source = fs::read_to_string(path).expect("declared module source must exist");
    let report = inspect(&source, module, test_source);
    for violation in report.violations {
        failures.push(format!(
            "{}: {}: {}",
            path.display(),
            violation.rule,
            violation.detail
        ));
    }
    let filename = path.file_name().unwrap().to_str().unwrap();
    if !["lib.rs", "mod.rs"].contains(&filename) && !report.modules.is_empty() {
        failures.push(format!(
            "{}: module-layout: children require directory mod.rs",
            path.display()
        ));
    }
    let directory = path.parent().unwrap();
    for (name, is_test) in report.modules {
        let leaf = directory.join(format!("{name}.rs"));
        let nested = directory.join(&name).join("mod.rs");
        assert_ne!(
            leaf.exists(),
            nested.exists(),
            "exactly one source required for {name} in {}",
            directory.display()
        );
        let child_path = if leaf.exists() { leaf } else { nested };
        if is_test && name == "tests" {
            assert_eq!(
                child_path.file_name().unwrap(),
                "tests.rs",
                "unit tests belong in tests.rs"
            );
        }
        let mut child_module = module.to_vec();
        child_module.push(name);
        walk(
            &child_path,
            &child_module,
            test_source || is_test,
            visited,
            failures,
        );
    }
}

fn rust_files(directory: &Path, files: &mut BTreeSet<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        assert!(
            !kind.is_symlink(),
            "source symlink needs review: {}",
            entry.path().display()
        );
        if kind.is_dir() {
            rust_files(&entry.path(), files);
        } else if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "rs")
        {
            files.insert(entry.path());
        }
    }
}

pub(crate) fn inspect_tree(root: &Path) -> Vec<String> {
    let mut visited = BTreeSet::new();
    let mut failures = Vec::new();
    walk(
        &root.join("src/lib.rs"),
        &[],
        false,
        &mut visited,
        &mut failures,
    );
    let mut files = BTreeSet::new();
    rust_files(&root.join("src"), &mut files);
    for orphan in files.difference(&visited) {
        failures.push(format!(
            "{}: module-layout: source is not declared",
            orphan.display()
        ));
    }
    failures
}
