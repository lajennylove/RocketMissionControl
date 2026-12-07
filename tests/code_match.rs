//! Compares the hook table and the REST route list in the docs with the Mission Control
//! source (plan Task 13.4). A hook added to the code without a row in the table, a route
//! added without a row in the list, or a row with no code behind it, fails the test.
//!
//! The source is the `MissionControl` checkout next to this repository, or the folder in the
//! `MISSIONCONTROL_DIR` environment variable. A missing folder fails the test: a comparison
//! that skips itself would pass when it checks nothing.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn source_dir() -> PathBuf {
    match std::env::var_os("MISSIONCONTROL_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../MissionControl"),
    }
}

fn read(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e}. Set MISSIONCONTROL_DIR to a Mission Control checkout.",
            path.display()
        )
    })
}

fn doc(name: &str) -> String {
    read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/views/docs").join(name))
}

/// The text between `start` and the next `end` in `s`, searching from `from`.
fn between<'a>(s: &'a str, from: usize, start: &str, end: &str) -> Option<(&'a str, usize)> {
    let a = s[from..].find(start)? + from + start.len();
    let b = s[a..].find(end)? + a;
    Some((&s[a..b], b + end.len()))
}

/// Strips the tags from one table cell, which holds text or one `<code>` element.
fn cell_text(cell: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in cell.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// (hook name, WordPress name, kind) for each row of the docs' hook table.
fn documented_hooks() -> BTreeSet<(String, String, String)> {
    let page = doc("hooks.propel");
    let mut rows = BTreeSet::new();
    let mut at = 0;
    while let Some((hook, next)) = between(&page, at, "<tr data-hook=\"", "\"") {
        let (row, end) = between(&page, next, ">", "</tr>").expect("a hook row ends");
        let cells: Vec<String> = row
            .split("<td>")
            .skip(1)
            .map(|c| cell_text(c.split("</td>").next().unwrap_or("")))
            .collect();
        assert!(cells.len() >= 3, "hook row {hook} needs three cells");
        assert_eq!(cells[0], hook, "the first cell of a hook row repeats its name");
        rows.insert((hook.to_string(), cells[1].clone(), cells[2].clone()));
        at = end;
    }
    rows
}

/// (hook name, WordPress name, kind) for each hook constant in `names.rs`, taken from the
/// module documentation's table and the constants' values.
fn code_hooks() -> BTreeSet<(String, String, String)> {
    let names = read(source_dir().join("crates/mission-control-core/src/hooks/names.rs"));
    let mut values = std::collections::BTreeMap::new();
    for line in names.lines() {
        if let Some(rest) = line.strip_prefix("pub const ") {
            let Some((constant, rest)) = rest.split_once(": &str = \"") else { continue };
            let value = rest.split('"').next().unwrap_or("");
            values.insert(constant.to_string(), value.to_string());
        }
    }
    let mut rows = BTreeSet::new();
    for line in names.lines() {
        let Some(row) = line.strip_prefix("//! | [`") else { continue };
        let Some((constant, rest)) = row.split_once("`] | `") else { continue };
        let Some((wordpress, rest)) = rest.split_once("` | ") else { continue };
        let kind = rest.split(" | ").next().unwrap_or("").to_string();
        let hook = values
            .get(constant)
            .unwrap_or_else(|| panic!("{constant} has a table row but no constant"));
        rows.insert((hook.clone(), wordpress.to_string(), kind));
    }
    // Every constant must have a table row too, or the comparison would miss it.
    let listed: BTreeSet<&String> = rows.iter().map(|(h, _, _)| h).collect();
    for (constant, value) in &values {
        assert!(
            listed.contains(value),
            "{constant} is not in names.rs's own table, so its WordPress name is unknown"
        );
    }
    rows
}

#[test]
fn the_hook_table_matches_the_code() {
    let docs = documented_hooks();
    let code = code_hooks();
    assert!(code.len() >= 20, "found only {} hooks in names.rs", code.len());
    let missing: Vec<_> = code.difference(&docs).collect();
    let extra: Vec<_> = docs.difference(&code).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "hook table and code differ.\nIn the code, not in the docs: {missing:#?}\nIn the docs, not in the code: {extra:#?}"
    );
}

/// "METHOD /path" for each row of the docs' route list.
fn documented_routes() -> BTreeSet<String> {
    let page = doc("rest_api.propel");
    let mut rows = BTreeSet::new();
    let mut at = 0;
    while let Some((route, next)) = between(&page, at, "<tr data-route=\"", "\"") {
        rows.insert(route.to_string());
        at = next;
    }
    rows
}

/// "METHOD /path" for each route attribute under `/mc-json/` in the REST modules, with the
/// catch-alls left out and each `<_>` written `{base}`, as the docs write it.
fn code_routes() -> BTreeSet<String> {
    let dir = source_dir().join("crates/mission-control/src/rest");
    let mut rows = BTreeSet::new();
    let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        for line in read(path).lines() {
            let Some(rest) = line.strip_prefix("#[rocket::") else { continue };
            let Some((method, rest)) = rest.split_once("(\"") else { continue };
            if !["get", "post", "put", "patch", "delete"].contains(&method) {
                continue;
            }
            let route = rest.split('"').next().unwrap_or("");
            if !route.starts_with("/mc-json") || route.contains("<_..>") {
                continue;
            }
            let route = route.replace("<_>", "{base}");
            let mut normal = String::new();
            let mut chars = route.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '<' {
                    let name: String = chars.by_ref().take_while(|c| *c != '>').collect();
                    normal.push_str(&format!("{{{name}}}"));
                } else {
                    normal.push(c);
                }
            }
            rows.insert(format!("{} {normal}", method.to_uppercase()));
        }
    }
    rows
}

#[test]
fn the_rest_route_list_matches_the_code() {
    let docs = documented_routes();
    let code = code_routes();
    assert!(code.len() >= 30, "found only {} routes in the code", code.len());
    let missing: Vec<_> = code.difference(&docs).collect();
    let extra: Vec<_> = docs.difference(&code).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "route list and code differ.\nIn the code, not in the docs: {missing:#?}\nIn the docs, not in the code: {extra:#?}"
    );
}
