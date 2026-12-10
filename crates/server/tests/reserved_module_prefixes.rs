//! H0-16 with the compiled modules: no kernel migration creates a table under
//! a module's `<id>_` namespace (ADR 0022). The prefixes come from the module
//! list itself, so adding a Karb needs no edit to the core's reserved list.

use karb_core::{db, module::table_prefixes, reserved};

#[test]
fn no_migration_uses_a_module_namespace() {
    let prefixes = table_prefixes(&karb_modules::all()).unwrap();
    assert!(prefixes.contains(&"faq_".to_owned()), "{prefixes:?}");
    let mut bad = Vec::new();
    for m in db::MIGRATOR.iter() {
        for t in reserved::tables_created_by(m.sql.as_str()) {
            if let Err(why) = reserved::check_table_with(&t, &prefixes) {
                bad.push(format!("migration {}: {why}", m.version));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // And the check bites: a kernel table in a module's namespace is refused.
    assert!(reserved::check_table_with("faq_cache", &prefixes).is_err());
}
