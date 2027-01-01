//! The dashboard's screen documents (UI primitives stage 6b-2, #670): every
//! file under `web/dashboard/src/lib/screens/` is `{screen, arguments, root}`
//! whose `root` is a view tree the kernel accepts, as written and with its
//! arguments' examples filled in. The files are read from disk at test time:
//! nothing is embedded. A site is built once, for the modules' own reads; a document
//! that shows one is checked where the build holds the module.

use karb_core::site::node::Node;
use karb_core::view::{self, Writer, check_view};
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::Once;

/// Props that hold words a person reads; a twin may differ only in these.
const WORDS: [&str; 9] = [
    "label",
    "title",
    "caption",
    "emptyTitle",
    "emptyText",
    "note",
    "hint",
    "error",
    "more",
];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/src/lib/screens")
}

/// Whether the build holds the module whose read the screen shows.
fn carried(stem: &str) -> bool {
    let module = |name: &str| stem.starts_with(&format!("{name}-"));
    (cfg!(feature = "appointments") || !module("appointments"))
        && (cfg!(feature = "charges") || !module("charges"))
        && (cfg!(feature = "mcp") || !module("mcp"))
}

/// The reads and the view Definitions, once for the whole test binary.
fn setup() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        // A module's reads are known once a site is built with the module.
        let build = async {
            let dir = tempfile::tempdir().unwrap();
            let config = karb_core::config::Config::minimal(dir.path());
            let _site = karb_server::app::build_app(config).await.unwrap();
        };
        std::thread::spawn(|| tokio::runtime::Runtime::new().unwrap().block_on(build))
            .join()
            .unwrap();
    });
}

/// The `.json` files of one folder as `(stem, document)`.
fn json_files(folder: &Path) -> Vec<(String, Value)> {
    let mut out = vec![];
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let text = std::fs::read_to_string(&path).unwrap();
        let doc = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{}: not JSON: {e}", path.display()));
        out.push((stem, doc));
    }
    out
}

/// Every screen document as `(stem, language folder or "", document)`,
/// sorted: the Persian files of the folder, then each language folder's.
fn documents() -> Vec<(String, String, Value)> {
    let mut out: Vec<(String, String, Value)> = json_files(&dir())
        .into_iter()
        .map(|(stem, doc)| (stem, String::new(), doc))
        .collect();
    for entry in std::fs::read_dir(dir()).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        let lang = path.file_name().unwrap().to_str().unwrap().to_owned();
        for (stem, doc) in json_files(&path) {
            out.push((stem, lang.clone(), doc));
        }
    }
    out.sort_by(|a, b| (&a.1, &a.0).cmp(&(&b.1, &b.0)));
    out
}

/// "bazdid-overview" or "en/bazdid-overview", for a message.
fn name(stem: &str, lang: &str) -> String {
    if lang.is_empty() {
        stem.to_owned()
    } else {
        format!("{lang}/{stem}")
    }
}

fn node_of(root: &Value) -> Node {
    serde_json::from_value(root.clone()).expect("the root reads as a node")
}

/// The node with this id, anywhere under `root`.
fn find<'a>(root: &'a Value, id: &str) -> Option<&'a Value> {
    if root["id"] == id {
        return Some(root);
    }
    root["children"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|c| find(c, id))
}

fn find_mut<'a>(root: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    if root["id"] == id {
        return Some(root);
    }
    root.get_mut("children")?
        .as_array_mut()?
        .iter_mut()
        .find_map(|c| find_mut(c, id))
}

fn arguments(doc: &Value) -> &Map<String, Value> {
    doc["arguments"]
        .as_object()
        .expect("arguments is an object")
}

/// The document's root with every argument's example set, as the
/// dashboard's `fill` sets a value: into `bind.where[<filter>]` or
/// `props[<prop>]` of the node the argument names.
fn filled(doc: &Value) -> Value {
    let mut root = doc["root"].clone();
    for (arg, a) in arguments(doc) {
        let id = a["node"].as_str().unwrap_or_default();
        let node =
            find_mut(&mut root, id).unwrap_or_else(|| panic!("argument {arg}: no node {id}"));
        let example = a["example"].clone();
        if let Some(filter) = a["where"].as_str() {
            node["bind"]["where"][filter] = example;
        } else if let Some(prop) = a["prop"].as_str() {
            node["props"][prop] = example;
        }
    }
    root
}

/// A copy of `root` with every word (a [`WORDS`] prop holding text that is
/// not a path and not a `text:` key of the module's words) set to ""; whether any was found.
fn without_words(root: &Value) -> (Value, bool) {
    fn blank(node: &mut Value, found: &mut bool) {
        if let Some(props) = node.get_mut("props").and_then(Value::as_object_mut) {
            for key in WORDS {
                let word = props
                    .get(key)
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.starts_with("{{") && !s.starts_with("text:"));
                if word {
                    props.insert(key.to_owned(), json!(""));
                    *found = true;
                }
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for c in children {
                blank(c, found);
            }
        }
    }
    let mut copy = root.clone();
    let mut found = false;
    blank(&mut copy, &mut found);
    (copy, found)
}

/// The keys of `header` and `states`, and `shape`: nothing unknown gets in.
/// The address gives a read its range, so a document never writes it: one
/// source, not two.
fn no_range_in_where(file: &str, node: &Value) {
    for key in ["from", "to"] {
        assert!(
            node["bind"]["where"].get(key).is_none(),
            "{file}: {key} comes from the address, not from a bind"
        );
    }
    for child in node["children"].as_array().into_iter().flatten() {
        no_range_in_where(file, child);
    }
}

fn trial_keys(file: &str, doc: &Value) {
    let only = |at: &str, v: &Value, known: &[&str]| {
        let object = v
            .as_object()
            .unwrap_or_else(|| panic!("{file}: {at} is not an object"));
        for k in object.keys() {
            assert!(
                known.contains(&k.as_str()),
                "{file}: {k} is not a key of {at}"
            );
        }
    };
    if let Some(shape) = doc.get("shape") {
        assert_eq!(shape, &json!(1), "{file}: shape");
    }
    if let Some(header) = doc.get("header") {
        only("header", header, &["title", "description"]);
    }
    if let Some(states) = doc.get("states") {
        only("states", states, &["nothingYet", "nothingHere"]);
        for (answer, words) in states.as_object().into_iter().flatten() {
            only(answer, words, &["emptyTitle", "emptyText"]);
        }
    }
}

#[test]
fn every_screen_document_passes_check_view() {
    setup();
    let docs = documents();
    let found: Vec<String> = docs.iter().map(|(s, l, _)| name(s, l)).collect();
    assert_eq!(
        found,
        [
            "appointments-all",
            "appointments-closed",
            "appointments-day",
            "appointments-past",
            "appointments-settings",
            "bazdid-clicks",
            "bazdid-devices",
            "bazdid-live",
            "bazdid-overview",
            "bazdid-pages",
            "bazdid-paths",
            "bazdid-places",
            "bazdid-sources",
            "charges-expenses",
            "charges-leases",
            "charges-overview",
            "charges-setup",
            "colleagues",
            "content-week",
            "crm-import",
            "crm-notice",
            "crm-pipeline",
            "crm-queue",
            "daftar",
            "daftar-query",
            "daftar-table",
            "end-users",
            "files",
            "fleet-requests",
            "fleet-sites",
            "guide",
            "languages",
            "mcp-keys",
            "modules-list",
            "operator-home",
            "outbox",
            "plans",
            "sales",
            "sales-numbers",
            "shop-categories",
            "shop-category",
            "shop-delivery",
            "shop-delivery-method",
            "shop-orders",
            "shop-product",
            "shop-products",
            "shop-request",
            "shop-requests",
            "shop-settings",
            "studio-list",
            "translations",
            "usage",
            "wallet",
        ],
        "the screen documents under web/dashboard/src/lib/screens"
    );
    for (stem, lang, doc) in &docs {
        let file = name(stem, lang);
        let mut keys: Vec<&str> = doc
            .as_object()
            .unwrap_or_else(|| panic!("{file}: not an object"))
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        // `shape`, `header` and `states` are read by the dashboard only; until
        // the kernel checks them, at least their keys are closed here.
        trial_keys(&file, doc);
        no_range_in_where(&file, &doc["root"]);
        keys.retain(|k| !["follow", "header", "shape", "states"].contains(k));
        assert_eq!(keys, ["arguments", "root", "screen"], "{file}: its keys");
        assert_eq!(
            doc["screen"],
            json!(stem),
            "{file}: screen is the file's name"
        );
        if !carried(stem) {
            continue;
        }
        let errors = check_view(&node_of(&doc["root"]), Writer::Person);
        assert!(errors.is_empty(), "{file}: {errors:?}");
    }
}

/// A module's read with a list is a page's, never the assistant's: whatever
/// view of rows is there, today's or a later one's, it may not bind one.
#[test]
fn the_assistant_binds_no_module_s_list() {
    setup();
    let views = view::views_json();
    let of_rows: Vec<&Value> = views
        .iter()
        .filter(|v| v["reads"]["source"] == "records")
        .collect();
    let reads = view::reads_json();
    let listed: Vec<&Value> = reads.iter().filter(|r| r["shape"] == "listed").collect();
    assert!(of_rows.iter().any(|v| v["type"] == "data-table"));
    assert!(!listed.is_empty() || !cfg!(feature = "appointments"));
    for v in &of_rows {
        for r in &listed {
            let at = format!("{} on {}", v["type"], r["name"]);
            let root = json!({"id": "", "type": "view", "props": {}, "children": [
                {"id": "a", "type": v["type"], "props": {}, "bind": {"from": r["name"]}}]});
            let codes = |by: Writer| -> Vec<String> {
                let errors = check_view(&node_of(&root), by).into_iter();
                errors.map(|(_, code)| code).collect()
            };
            let taken = codes(Writer::Person);
            assert!(
                !taken.contains(&"bind.source".to_owned()),
                "{at}: {taken:?}"
            );
            let refused = codes(Writer::Assistant);
            // Not offered at all, or offered with a read of its own.
            let known = ["view.not_offered", "bind.source"];
            assert!(
                refused.iter().any(|c| known.contains(&c.as_str())),
                "{at}: {refused:?}"
            );
        }
    }
}

#[test]
fn a_screen_document_is_written_as_the_kernel_reads_it() {
    setup();
    for (stem, lang, doc) in documents() {
        let file = name(&stem, &lang);
        let root = &doc["root"];
        // `Node` ignores a key it does not know and writes `props` always, so
        // a misspelt key or a node without `props` is a difference here.
        let again = serde_json::to_value(node_of(root)).unwrap();
        assert_eq!(
            &again, root,
            "{file}: the root is not as the kernel writes it"
        );
        assert_eq!(root["id"], json!(""), "{file}: the root's id");
        assert_eq!(root["type"], json!("view"), "{file}: the root's type");
        assert_eq!(root["props"], json!({}), "{file}: the root's props");
    }
}

#[test]
fn an_argument_names_a_filter_or_a_prop_that_is_not_a_fact() {
    setup();
    for (stem, lang, doc) in documents() {
        let file = name(&stem, &lang);
        for (arg, a) in arguments(&doc) {
            let at = format!("{file}: argument {arg}");
            let known = ["node", "where", "prop", "example"];
            let object = a
                .as_object()
                .unwrap_or_else(|| panic!("{at}: not an object"));
            assert!(
                object.keys().all(|k| known.contains(&k.as_str())),
                "{at}: an unknown key"
            );
            let id = a["node"]
                .as_str()
                .unwrap_or_else(|| panic!("{at}: no node"));
            let node = find(&doc["root"], id).unwrap_or_else(|| panic!("{at}: no node {id}"));
            assert!(
                a.get("example").is_some_and(|e| !e.is_null()),
                "{at}: no example"
            );
            match (a["where"].as_str(), a["prop"].as_str()) {
                (Some(filter), None) => {
                    let from = node["bind"]["from"]
                        .as_str()
                        .unwrap_or_else(|| panic!("{at}: node {id} has no bind"));
                    let read = view::read(from).unwrap_or_else(|| panic!("{at}: no read {from}"));
                    assert!(
                        read.filters.contains(&filter),
                        "{at}: {from} has no filter {filter}"
                    );
                }
                (None, Some(prop)) => {
                    let type_ = node["type"].as_str().unwrap_or_default();
                    let decl = view::view(type_).unwrap_or_else(|| panic!("{at}: no view {type_}"));
                    let field = &decl.schema["properties"][prop];
                    assert!(field.is_object(), "{at}: {type_} has no prop {prop}");
                    assert!(
                        field["x-fact"] != json!(true),
                        "{at}: {type_}.{prop} is a fact, and an argument never fills a fact"
                    );
                }
                _ => panic!("{at}: exactly one of where and prop"),
            }
        }
    }
}

#[test]
fn a_screen_filled_with_its_examples_still_passes() {
    setup();
    for (stem, lang, doc) in documents() {
        let file = name(&stem, &lang);
        let root = filled(&doc);
        assert!(
            arguments(&doc).is_empty() || root != doc["root"],
            "{file}: filling changed nothing"
        );
        if !carried(&stem) {
            continue;
        }
        let errors = check_view(&node_of(&root), Writer::Person);
        assert!(errors.is_empty(), "{file}, filled: {errors:?}");
    }
}

#[test]
fn the_english_twin_differs_only_in_words() {
    let docs = documents();
    let get = |stem: &str, lang: &str| {
        docs.iter()
            .find(|(s, l, _)| s == stem && l == lang)
            .map(|(_, _, d)| d)
    };
    for (stem, lang, doc) in &docs {
        let (blank, has_words) = without_words(&doc["root"]);
        if lang.is_empty() {
            // A Persian document that holds words has an English twin.
            assert!(
                !has_words || get(stem, "en").is_some(),
                "{stem}: it holds words and has no en/{stem}.json"
            );
            continue;
        }
        let file = name(stem, lang);
        let fa = get(stem, "").unwrap_or_else(|| panic!("{file}: no Persian {stem}.json"));
        assert_eq!(doc["screen"], fa["screen"], "{file}: screen");
        assert_eq!(doc["arguments"], fa["arguments"], "{file}: arguments");
        let (fa_blank, _) = without_words(&fa["root"]);
        assert_eq!(
            blank, fa_blank,
            "{file}: it differs from {stem}.json in more than words"
        );
    }
}

/// No server source names the documents. While `arguments` is provisional no
/// document is stored in a database (the founder, 28 December); this is a
/// tripwire for that, not a proof: it does not watch what a browser sends.
#[test]
fn no_server_source_names_the_documents() {
    fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, found);
            } else if p.extension().is_some_and(|x| x == "rs")
                && p.components().any(|c| c.as_os_str() == "src")
                && std::fs::read_to_string(&p)
                    .unwrap()
                    .contains("lib/screens/")
                && std::fs::read_to_string(&p).unwrap().contains(".json")
            {
                found.push(p.display().to_string());
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
        &mut found,
    );
    assert!(found.is_empty(), "{found:?} names a screen document");
}

/// What the program's admin may run, as `GET /v1/commands` says it.
#[cfg(feature = "mcp")]
async fn served_commands() -> Vec<Value> {
    served("/v1/commands").await.as_array().unwrap().clone()
}

/// One answer of the running program, to its admin.
#[cfg(any(feature = "shop", feature = "mcp"))]
async fn served(path: &str) -> Value {
    use axum::body::Body;
    use axum::http::{Request, header};
    use http_body_util::BodyExt;
    use karb_core::auth::create_user;
    use karb_core::config::Config;
    use karb_server::app::build_app;
    use tower::ServiceExt;

    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let login = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "admin", "password": "pw-123456"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(login).await.unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let get = Request::get(path)
        .header(header::COOKIE, cookie.split(';').next().unwrap())
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(get).await.unwrap();
    assert!(res.status().is_success(), "{path}: {}", res.status());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&body).unwrap()
}

/// Every record type the program serves: name -> (schema, title field).
#[cfg(feature = "shop")]
async fn record_types() -> std::collections::BTreeMap<String, (Value, String)> {
    let (modules, views) = (served("/v1/modules").await, served("/v1/views").await);
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    modules
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["entities"].as_array().cloned().unwrap_or_default())
        .map(|e| {
            (
                text(&e["type"]),
                (e["schema"].clone(), text(&e["title_field"])),
            )
        })
        .chain(views["reads"].as_array().unwrap().iter().flat_map(|r| {
            let parts = r["parts"].as_object().into_iter().flatten();
            let lists = parts.filter(|(_, part)| part["list"] == true);
            lists.map(|(_, part)| (text(&r["name"]), (part["schema"].clone(), String::new())))
        }))
        .collect()
}

#[cfg(feature = "shop")]
fn nodes<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(node);
    for child in node["children"].as_array().into_iter().flatten() {
        nodes(child, out);
    }
}

/// A list's columns, a record page's title and its badge: a name that is no
/// field is found here, not on a person's screen: a list passes over a name it
/// does not know. The documents name the shop's records, so it needs the shop.
#[cfg(feature = "shop")]
#[tokio::test]
async fn the_fields_a_document_names_are_fields_of_its_record_type() {
    let types = record_types().await;
    let mut checked = 0;
    let mut badges = vec![];
    for (stem, lang, doc) in documents() {
        let file = name(&stem, &lang);
        let mut all = vec![];
        nodes(&doc["root"], &mut all);
        for node in all {
            let from = node["bind"]["from"].as_str().unwrap_or_default();
            let mut named: Vec<&str> = vec![];
            for column in node["props"]["columns"].as_array().into_iter().flatten() {
                named.push(match column.as_str() {
                    Some(name) => name,
                    None => {
                        let label = column["label"].as_str().unwrap_or_default();
                        assert!(
                            label.starts_with("text:"),
                            "{file}: a column's label is a text: key, not {label:?}"
                        );
                        column["field"].as_str().unwrap()
                    }
                });
            }
            if let Some(badge) = node["props"]["badge"].as_str() {
                named.push(badge);
                let record = node["bind"]["where"]["type"].as_str().unwrap();
                badges.push(format!("{record}.{badge}"));
                let field = &types[record].0["properties"][badge];
                assert!(
                    field["type"] == "boolean"
                        && field["x-labels"].as_array().is_some_and(|w| w.len() == 2),
                    "{file}: a badge is a yes/no with two words of its own, not {badge}"
                );
            }
            let titled = node["type"] == "view-head" && !from.is_empty();
            if named.is_empty() && !titled {
                continue;
            }
            if !carried(&stem) {
                continue;
            }
            let record = match from.starts_with("entities.") {
                true => node["bind"]["where"]["type"].as_str().unwrap(),
                false => from,
            };
            let (schema, title) = types
                .get(record)
                .unwrap_or_else(|| panic!("{file}: no record type {record}"));
            if titled {
                named.push(title);
            }
            for column in named {
                assert!(
                    (column == "updated_at" && record != from)
                        || schema["properties"].get(column).is_some(),
                    "{file}: {record} has no field {column}"
                );
                checked += 1;
            }
        }
    }
    let of_bookings = if cfg!(feature = "appointments") {
        21
    } else {
        0
    };
    let of_rent = if cfg!(feature = "charges") { 16 } else { 0 };
    // The access keys' table: eight fields of a key.
    let of_keys = if cfg!(feature = "mcp") { 8 } else { 0 };
    assert_eq!(checked, 19 + of_bookings + of_rent + of_keys);
    // Which fields carry a badge is a short, known list: a colour is decided per field.
    assert_eq!(
        badges,
        ["shop_category.published", "shop_product.published"]
    );
}

/// A table's search field is the read's own `q`: only on a read that has one,
/// and never beside a search the document fixed.
#[test]
fn a_table_s_search_field_is_the_read_s_own_q() {
    setup();
    fn walk(node: &Value, out: &mut Vec<Value>) {
        if node["type"] == "data-table" && node["props"]["search"] == true {
            out.push(node.clone());
        }
        for c in node["children"].as_array().into_iter().flatten() {
            walk(c, out);
        }
    }
    for (stem, lang, doc) in documents() {
        let mut found = vec![];
        walk(&doc["root"], &mut found);
        for node in found {
            let from = node["bind"]["from"].as_str().unwrap_or_default();
            assert!(
                ["entities.list", "daftar.browse"].contains(&from),
                "{}: {from} has no q",
                name(&stem, &lang)
            );
            assert!(
                node["bind"]["where"]["q"].is_null(),
                "{}",
                name(&stem, &lang)
            );
        }
    }
    for from in ["entities.list", "daftar.browse"] {
        let read = view::read(from).unwrap_or_else(|| panic!("no read {from}"));
        assert!(read.filters.contains(&"q"), "{from}");
    }
}

/// A table's one-field filter is the entity route's `by`: on no other read.
#[test]
fn a_table_s_filter_is_the_entity_route_s() {
    fn walk(node: &Value, out: &mut Vec<Value>) {
        if node["type"] == "data-table" && !node["props"]["filter"].is_null() {
            out.push(node.clone());
        }
        for c in node["children"].as_array().into_iter().flatten() {
            walk(c, out);
        }
    }
    for (stem, lang, doc) in documents() {
        let mut found = vec![];
        walk(&doc["root"], &mut found);
        for node in found {
            assert_eq!(
                node["bind"]["from"],
                "entities.list",
                "{}",
                name(&stem, &lang)
            );
        }
    }
}

/// A button that runs a command: the command has a line in a page's
/// `press.json`, is real, takes no more than the row gives, and a command
/// without a version says why pressing it twice harms nothing. The list is
/// closed: a new line is a kernel reviewer's or the second reviewer's yes.
#[cfg(feature = "mcp")]
#[tokio::test]
async fn a_command_a_button_runs_is_on_the_short_list() {
    let mut lines = std::collections::BTreeMap::new();
    let routes = dir().join("../../routes");
    for page in std::fs::read_dir(&routes).unwrap() {
        let file = page.unwrap().path().join("press.json");
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let list: Map<String, Value> = serde_json::from_str(&text).unwrap();
        for (command, facts) in list {
            assert!(
                lines.insert(command.clone(), facts).is_none(),
                "{command} has two lines"
            );
        }
    }
    assert_eq!(
        lines.keys().collect::<Vec<_>>(),
        ["availability_override.delete", "mcp.key.revoke"],
        "a new line needs the reviewer's yes: it may send, pay or erase nothing"
    );
    // Every command a document names is on the list.
    fn pressed<'a>(node: &'a Value, out: &mut Vec<&'a str>) {
        out.extend(node["on"]["press"]["command"].as_str());
        for child in node["children"].as_array().into_iter().flatten() {
            pressed(child, out);
        }
    }
    for (stem, lang, doc) in documents() {
        let mut used = vec![];
        pressed(&doc["root"], &mut used);
        for command in used {
            assert!(
                lines.contains_key(command),
                "{}: {command} has no line",
                name(&stem, &lang)
            );
        }
    }
    let commands = served_commands().await;
    for (command, facts) in &lines {
        let schema = &commands
            .iter()
            .find(|c| c["name"] == command.as_str())
            .unwrap_or_else(|| panic!("{command} is no command"))["input_schema"];
        let required: Vec<&str> = schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            required.iter().all(|f| matches!(*f, "id" | "version")),
            "{command} needs more than a row gives: {required:?}"
        );
        assert_eq!(
            schema["properties"].get("version").is_none(),
            facts["no_version"]
                .as_str()
                .is_some_and(|why| !why.is_empty()),
            "{command}: a command without a version says why, one with a version does not"
        );
    }
}

/// The kernel's check of a button that runs a command: on a row, for a
/// person, with the row's id and version and nothing fixed, and without an
/// address. Every other way of writing it is refused.
#[test]
fn a_button_runs_a_command_only_on_a_row_and_never_for_the_assistant() {
    setup();
    let press = json!({"press": {"command": "a.b", "input": {"id": "{{item.id}}", "version": "{{item.version}}"}}});
    let errors = |button: Value, in_head: bool, by: Writer| {
        let holder = if in_head {
            json!({"id": "h", "type": "view-head", "props": {"title": "x"}, "children": [button]})
        } else {
            json!({"id": "t", "type": "data-table", "props": {"label": "x"},
                "bind": {"from": "entities.list", "where": {"type": "x"}}, "children": [button]})
        };
        let root = json!({"id": "", "type": "view", "props": {}, "children": [holder]});
        check_view(&node_of(&root), by)
            .into_iter()
            .map(|(_, code)| code)
            .collect::<Vec<_>>()
    };
    let button =
        |on: Value| json!({"id": "b", "type": "view-action", "props": {"label": "x"}, "on": on});
    assert_eq!(
        errors(button(press.clone()), false, Writer::Person),
        [""; 0]
    );
    assert!(!errors(button(press.clone()), false, Writer::Assistant).is_empty());
    assert_eq!(
        errors(button(press.clone()), true, Writer::Person),
        ["view.path"]
    );
    let mut both = button(press.clone());
    both["props"]["href"] = json!("/a");
    assert_eq!(errors(both, false, Writer::Person), ["node.on"]);
    let neither = json!({"id": "b", "type": "view-action", "props": {"label": "x"}});
    assert_eq!(errors(neither, false, Writer::Person), ["required"]);
    for wrong in [
        json!({"press": {"command": "a.b", "input": {}}}),
        json!({"press": {"command": "a.b", "input": {"id": "n1"}}}),
        json!({"press": {"command": "a.b", "input": {"id": "{{item.id}}", "reason": "x"}}}),
        json!({"press": {"command": "a.b", "input": {"id": "{{item.id}}", "version": "3"}}}),
        json!({"press": {"command": "a.b", "input": {"id": "{{item.id}}"}, "then": "/x"}}),
        json!({"submit": {}}),
    ] {
        assert_eq!(
            errors(button(wrong.clone()), false, Writer::Person),
            ["node.on"],
            "{wrong}"
        );
    }
}

#[test]
fn a_button_that_asks_stands_in_a_head_and_is_answered_by_exactly_one_view() {
    setup();
    let button = |props: Value| json!({"id": "up", "type": "view-action", "props": props});
    let ask = json!({"label": "x", "asks": "upload", "may": "storage:write"});
    let grid = |id: &str| json!({"id": id, "type": "files-grid", "props": {}});
    let errors = |button: Value, mut rest: Vec<Value>| {
        let mut children = vec![
            json!({"id": "h", "type": "view-head", "props": {"title": "x"}, "children": [button]}),
        ];
        children.append(&mut rest);
        let root = json!({"id": "", "type": "view", "props": {}, "children": children});
        check_view(&node_of(&root), Writer::Person)
            .into_iter()
            .map(|(_, code)| code)
            .collect::<Vec<_>>()
    };
    assert_eq!(errors(button(ask.clone()), vec![grid("a")]), [""; 0]);
    assert_eq!(errors(button(ask.clone()), vec![]), ["view.unanswered"]);
    assert_eq!(
        errors(button(ask.clone()), vec![grid("a"), grid("b")]),
        ["view.unanswered"]
    );
    let mut with = ask.clone();
    with["href"] = json!("/a");
    assert_eq!(errors(button(with), vec![grid("a")]), ["invalid"]);
    let without = json!({"label": "x", "asks": "upload"});
    assert_eq!(errors(button(without), vec![grid("a")]), ["required"]);
    let other = json!({"label": "x", "asks": "print", "may": "storage:write"});
    assert!(!errors(button(other), vec![grid("a")]).is_empty());
    let on_a_row = json!({"id": "t", "type": "data-table", "props": {"label": "x"},
        "bind": {"from": "entities.list", "where": {"type": "x"}}, "children": [button(ask)]});
    let root = json!({"id": "", "type": "view", "props": {}, "children": [on_a_row, grid("a")]});
    let codes: Vec<String> = check_view(&node_of(&root), Writer::Person)
        .into_iter()
        .map(|(_, code)| code)
        .collect();
    assert_eq!(codes, ["view.path"]);
}
