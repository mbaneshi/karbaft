//! Turns `countries/<CC>/profile.toml` into constants. A file that lacks a key,
//! or breaks a rule below, stops the build; a running site never reads a file.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dir = Path::new("../../countries");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("countries/")
        .map(|e| e.expect("entry").path().join("profile.toml"))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let (mut out, mut all, mut codes) = (String::new(), String::new(), vec!["IR".to_owned()]);
    for path in files {
        println!("cargo::rerun-if-changed={}", path.display());
        let name = path.display();
        let text = fs::read_to_string(&path).expect("profile.toml");
        let file: toml::Table = text.parse().unwrap_or_else(|e| panic!("{name}: {e}"));
        let key = |section: &str, key: &str| {
            file.get(section)
                .and_then(|s| s.get(key))
                .and_then(toml::Value::as_str)
                .unwrap_or_else(|| panic!("{name}: no text `{key}` under [{section}]"))
                .to_owned()
        };
        let code = key("country", "code");
        let dial = key("country", "phone_country_code");
        let mobile = key("phone", "mobile");
        let example = key("phone", "example");
        assert!(
            code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()) && code != "IR",
            "{name}: `code` is two capital letters, and Iran's rules are code"
        );
        assert!(
            !dial.is_empty() && dial.bytes().all(|b| b.is_ascii_digit()) && !dial.starts_with('0'),
            "{name}: `phone_country_code` is digits"
        );
        assert!(
            !mobile.is_empty() && mobile.bytes().all(|b| b == b'#' || b.is_ascii_digit()),
            "{name}: `mobile` is digits and `#`"
        );
        writeln!(
            out,
            "pub const {code}: Profile = Profile {{ code: {code:?}, phone_country_code: {dial:?}, \
             mobile: {mobile:?}, example: {example:?} }};"
        )
        .expect("write");
        write!(all, "&{code}, ").expect("write");
        codes.push(code);
    }
    let listed: Vec<String> = codes.iter().map(|c| format!("`{c}`")).collect();
    writeln!(out, "pub const ALL: &[&Profile] = &[{all}];").expect("write");
    writeln!(out, "const CODES: &str = {:?};", listed.join(" or ")).expect("write");
    let to = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("profiles.rs");
    fs::write(to, out).expect("profiles.rs");
}
