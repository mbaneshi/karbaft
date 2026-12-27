//! A site recipe: one small JSON file of choices that becomes a site. It
//! names an industry pack, how it should look, its languages and the
//! business it is for; `karb pack apply --recipe <file>` turns it into what
//! `pack apply` already takes (a pack in one direction, its theme, its vars)
//! and applies it. A recipe can choose nothing the engine cannot already do.
//! Box: engine (the control room may write one; a site never reads another's).

use crate::app::AppState;
use crate::pack::{self, Pack, PackChange, PackVars};
use anyhow::Context;
use karb_core::config::Config;
use karb_core::settings::SettingsGroup;
use karb_core::settings::languages::Languages;
use karb_core::site::theme::ThemeSettings;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// The format this build reads.
pub const FORMAT: u32 = 1;
/// The largest recipe file read, in bytes.
pub const MAX_FILE: u64 = 8 * 1024;

/// One site, as choices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// The recipe format: `1`.
    pub recipe: u32,
    /// The industry pack: a built-in name (`professional`) or a directory
    /// holding a `pack.json` (`packs/dental`).
    pub pack: String,
    /// One of the pack's own directions, by id (`karb pack directions`
    /// lists them): a whole theme and some block variants. Left out, the
    /// pack as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Changes to the theme, on top of the direction's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<RecipeTheme>,
    /// The site's base language and its extra languages. The base language
    /// decides the reading direction of the pages. Left out, the pack's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Languages>,
    /// What a person typed about the business; it fills the pack's
    /// `{{key}}` placeholders, as data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business: Option<Business>,
}

/// The theme keys a recipe may set. Each is a key of the site's theme
/// settings, so the values and their checks are the theme's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecipeTheme {
    /// A look id from `design/tokens/looks.json` (`soft`, `minimal`, ...):
    /// shape, depth, borders and pattern, never a colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// The brand's main colour, `#RRGGBB`. Giving it or `accent` switches
    /// the theme to the business's own colours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^#[0-9A-Fa-f]{6}$"))]
    pub primary: Option<String>,
    /// The brand's second colour, `#RRGGBB`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^#[0-9A-Fa-f]{6}$"))]
    pub accent: Option<String>,
    /// The pair of typefaces, by the theme's own id (`vazirmatn`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_pair: Option<String>,
    /// `sharp`, `soft` or `round`, as the theme names them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roundness: Option<String>,
}

/// The keys of a vars file ([`pack::VAR_KEYS`]), with the same limits and
/// forms: a phone takes digits, `+`, `-` and spaces; `map_link` an
/// `https://` link; `instagram` a page name or its link.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Business {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub council_number: Option<String>,
}

/// The recipe's JSON Schema, as `packs/recipe.schema.json` holds it.
pub fn schema() -> Value {
    serde_json::to_value(schemars::schema_for!(Recipe)).expect("the schema serializes")
}

fn hex_colour(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl Recipe {
    /// Reads and checks the shape; an unknown key refuses the file.
    pub fn from_file(path: &Path) -> anyhow::Result<Recipe> {
        let len = std::fs::metadata(path)
            .with_context(|| format!("reading {}", path.display()))?
            .len();
        anyhow::ensure!(len <= MAX_FILE, "recipe file over {MAX_FILE} bytes");
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Recipe::from_json(&text)
    }

    pub fn from_json(text: &str) -> anyhow::Result<Recipe> {
        let recipe: Recipe = serde_json::from_str(text).context("the recipe is not valid")?;
        anyhow::ensure!(
            recipe.recipe == FORMAT,
            "recipe format {} is not {FORMAT}",
            recipe.recipe
        );
        Ok(recipe)
    }

    /// The business part as the pack's vars, through the vars file's own
    /// checks. A refused business value is named by its key, not repeated.
    pub fn vars(&self) -> anyhow::Result<PackVars> {
        let Some(b) = &self.business else {
            return Ok(PackVars::default());
        };
        let Value::Object(fields) = serde_json::to_value(b)? else {
            unreachable!("a struct serializes as an object");
        };
        let mut lines = String::new();
        for (key, value) in &fields {
            let value = value.as_str().unwrap_or_default();
            anyhow::ensure!(
                !value.chars().any(char::is_control),
                "recipe business.{key} holds a control character"
            );
            lines.push_str(&format!("{key}={value}\n"));
        }
        PackVars::from_text(&lines).context("recipe business")
    }

    /// The pack this recipe names, in its direction, with the recipe's
    /// theme and languages on top. Reads only the pack; no site is opened.
    pub fn pack(&self) -> anyhow::Result<Pack> {
        let written = pack::load(&self.pack)?;
        let mut pack = pack::directed(&written, self.direction.as_deref())?;
        if let Some(t) = &self.theme {
            themed(&mut pack, t)?;
        }
        if let Some(languages) = &self.languages {
            // Here, not at the settings write: by then modules are switched.
            anyhow::ensure!(
                languages.check().is_ok(),
                "recipe languages: the base is not listed again, none twice, and `fa` is not an extra language"
            );
            pack.languages = Some(languages.clone());
        }
        Ok(pack)
    }

    /// Applies the recipe as `pack apply` applies a pack: only what the
    /// site lacks, nothing written on a dry run.
    pub async fn apply(&self, state: &AppState, dry_run: bool) -> anyhow::Result<Vec<PackChange>> {
        let (pack, vars) = (self.pack()?, self.vars()?);
        pack::apply(state, &pack, &vars, dry_run).await
    }
}

/// Lays a recipe's theme keys on a pack, with the theme's own checks. Also
/// what `pack apply --primary/--accent` does.
pub fn themed(pack: &mut Pack, t: &RecipeTheme) -> anyhow::Result<()> {
    let mut theme = serde_json::to_value(&pack.theme)?;
    for (key, value) in [("primary", &t.primary), ("accent", &t.accent)] {
        if let Some(v) = value {
            anyhow::ensure!(hex_colour(v), "recipe theme.{key} takes #RRGGBB");
            theme[key] = Value::String(v.clone());
            theme["preset"] = Value::String("custom".to_owned());
        }
    }
    for (key, value) in [
        ("look", &t.look),
        ("type_pair", &t.type_pair),
        ("roundness", &t.roundness),
    ] {
        if let Some(v) = value {
            theme[key] = Value::String(v.clone());
        }
    }
    pack.theme = serde_json::from_value::<ThemeSettings>(theme)
        .map_err(|e| anyhow::anyhow!("recipe theme: {e}"))?;
    Ok(())
}

/// `karb pack apply --recipe <file>`: the recipe is read and resolved
/// before the site is opened, so a bad file changes nothing.
pub async fn apply_cli(
    config: Config,
    path: &Path,
    dry_run: bool,
    demo: bool,
    public_sample: bool,
) -> anyhow::Result<()> {
    let recipe = Recipe::from_file(path)?;
    let (pack, vars) = (recipe.pack()?, recipe.vars()?);
    // The named pack's sample data, on the recipe's look and business.
    let sample = match demo {
        true => crate::pack_demo::Demo::of(&pack)?,
        false => None,
    };
    if demo && sample.is_none() {
        println!("pack {} has no demo data", pack.id);
    }
    let sample = demo.then(|| sample.unwrap_or_default());
    if let Some(d) = &recipe.direction {
        println!("direction {d}");
    }
    let caps = crate::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = crate::app::build_state(config, modules, caps).await?;
    let changes = crate::pack_demo::apply(&state, &pack, &vars, sample.as_ref(), dry_run).await?;
    for change in changes {
        println!("{change}");
    }
    // After the recipe: a refused apply switches nothing.
    if public_sample {
        println!(
            "{}",
            crate::sample_site::apply_switch(&state, dry_run).await?
        );
    }
    if dry_run {
        eprintln!("dry run: nothing written");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(extra: &str) -> anyhow::Result<Recipe> {
        Recipe::from_json(&format!(
            r#"{{"recipe": 1, "pack": "professional"{extra}}}"#
        ))
    }

    #[test]
    fn the_smallest_recipe_is_the_pack_as_written() {
        let r = recipe("").unwrap();
        let written = pack::load("professional").unwrap();
        assert_eq!(
            serde_json::to_value(r.pack().unwrap()).unwrap(),
            serde_json::to_value(written).unwrap()
        );
        assert_eq!(r.vars().unwrap(), PackVars::default());
    }

    #[test]
    fn an_unknown_key_or_format_is_refused() {
        assert!(recipe(r#", "colour": "red""#).is_err());
        assert!(Recipe::from_json(r#"{"recipe": 2, "pack": "professional"}"#).is_err());
        assert!(recipe(r#", "business": {"owner": "x"}"#).is_err());
    }

    #[test]
    fn the_theme_part_sets_theme_keys_and_refuses_what_the_theme_refuses() {
        let r = recipe(r##", "theme": {"look": "bento", "primary": "#112233"}"##).unwrap();
        let theme = serde_json::to_value(r.pack().unwrap().theme).unwrap();
        assert_eq!(theme["look"], "bento");
        assert_eq!(theme["primary"], "#112233");
        assert_eq!(theme["preset"], "custom");

        let bad = |t: &str| recipe(&format!(r#", "theme": {t}"#)).unwrap().pack();
        assert!(bad(r#"{"look": "no-such-look"}"#).is_err());
        assert!(bad(r#"{"primary": "red"}"#).is_err());
        assert!(bad(r#"{"type_pair": "comic"}"#).is_err());

        let langs = |l: &str| recipe(&format!(r#", "languages": {l}"#)).unwrap().pack();
        assert!(langs(r#"{"enabled": ["en"]}"#).is_ok());
        assert!(langs(r#"{"enabled": ["fa"]}"#).is_err());
        assert!(langs(r#"{"enabled": ["en", "en"]}"#).is_err());
        assert!(langs(r#"{"base": "en", "enabled": ["en"]}"#).is_err());
    }

    #[test]
    fn the_business_part_goes_through_the_vars_checks() {
        let r = recipe(r#", "business": {"business_name": "دفتر نمونه", "phone": "۰۷۱-۱۲۳۴"}"#)
            .unwrap();
        let vars = r.vars().unwrap();
        assert_eq!(vars.business_name.as_deref(), Some("دفتر نمونه"));
        assert_eq!(vars.phone.as_deref(), Some("071-1234"));

        let bad = |b: &str| recipe(&format!(r#", "business": {b}"#)).unwrap().vars();
        assert!(bad(r#"{"phone": "call me"}"#).is_err());
        assert!(bad(r#"{"map_link": "http://x"}"#).is_err());
        assert!(bad(r#"{"city": "a\nb"}"#).is_err());
        // A refusal names the key, never the value.
        let e = format!("{:#}", bad(r#"{"phone": "call me"}"#).unwrap_err());
        assert!(e.contains("phone") && !e.contains("call me"), "{e}");
    }

    #[test]
    fn an_unknown_direction_is_refused_with_the_choices() {
        let e = recipe(r#", "direction": "loud""#)
            .unwrap()
            .pack()
            .unwrap_err();
        assert!(format!("{e:#}").contains("default"), "{e:#}");
    }

    #[test]
    fn the_schema_file_is_the_schema_of_the_type() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/recipe.schema.json");
        let want = serde_json::to_string_pretty(&schema()).unwrap() + "\n";
        if std::env::var_os("KARB_WRITE_SCHEMA").is_some() {
            std::fs::write(&path, &want).unwrap();
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            have, want,
            "packs/recipe.schema.json is stale: run the test once with KARB_WRITE_SCHEMA=1"
        );
    }
}
