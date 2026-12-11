//! E1 runtime definitions: typed, data-only, no loops, no user code.
//! A definition is JSON; `typecheck_*` reject anything that names an unknown
//! field, type, command or mismatched value, before it is ever stored.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Kind {
    Text {
        #[serde(default)]
        max: Option<usize>,
    },
    Int {
        #[serde(default)]
        min: Option<i64>,
        #[serde(default)]
        max: Option<i64>,
    },
    /// Integer rials (K11).
    Money,
    Bool,
    /// `YYYY-MM-DD` (Gregorian storage; display is the UI's job).
    Date,
    Enum {
        values: Vec<String>,
    },
    Phone,
    /// `target` = a runtime type name, or `module:entity_type` for a compiled one.
    Ref {
        target: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name: String,
    pub label: String,
    #[serde(flatten)]
    pub kind: Kind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub unique: bool,
    /// Personal data: kept out of audit values and redacted before AI (K6).
    #[serde(default)]
    pub personal: bool,
    /// Permission needed to set this field (field-level permission).
    #[serde(default)]
    pub write_perm: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    In,
}

/// A bounded predicate: comparisons and boolean structure over one record's
/// fields (and the acting user's id). No arithmetic, no calls, no loops.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "p", rename_all = "snake_case")]
pub enum Pred {
    Cmp { field: String, op: Op, value: Value },
    IsSet { field: String },
    And { all: Vec<Pred> },
    Or { any: Vec<Pred> },
    Not { not: Box<Pred> },
    /// Row-level: the record's `field` holds the acting user's id.
    ActorIs { field: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "c", rename_all = "snake_case")]
pub enum Constraint {
    RequiredWhen { field: String, when: Pred },
    Deny { when: Pred, message: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Views {
    #[serde(default)]
    pub form: Vec<String>,
    #[serde(default)]
    pub list: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDef {
    pub name: String,
    pub label: String,
    pub fields: Vec<FieldDef>,
    #[serde(default)]
    pub constraints: Vec<Constraint>,
    /// Row-level read rule; `None` = anyone holding the read permission.
    #[serde(default)]
    pub visible_when: Option<Pred>,
    #[serde(default)]
    pub views: Views,
}

/// What a definition may refer to.
pub struct Known<'a> {
    pub compiled_types: &'a HashSet<String>,
    pub runtime_types: &'a BTreeMap<String, TypeDef>,
}

fn is_ident(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some('a'..='z')) && c.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

impl TypeDef {
    pub fn field(&self, name: &str) -> Option<&FieldDef> {
        self.fields.iter().find(|f| f.name == name)
    }
}

/// Every error in a type definition, or empty.
pub fn typecheck_type(def: &TypeDef, known: &Known) -> Vec<String> {
    let mut e = Vec::new();
    if !is_ident(&def.name) {
        e.push(format!("type name {:?} is not an identifier", def.name));
    }
    let mut seen = HashSet::new();
    for f in &def.fields {
        if !is_ident(&f.name) {
            e.push(format!("field name {:?} is not an identifier", f.name));
        }
        if !seen.insert(&f.name) {
            e.push(format!("field {:?} declared twice", f.name));
        }
        match &f.kind {
            Kind::Enum { values } if values.is_empty() => {
                e.push(format!("enum field {:?} has no values", f.name))
            }
            Kind::Ref { target } => {
                let ok = target == &def.name
                    || known.runtime_types.contains_key(target)
                    || known.compiled_types.contains(target);
                if !ok {
                    e.push(format!("field {:?} refers to unknown type {target:?}", f.name));
                }
            }
            Kind::Int { min: Some(a), max: Some(b) } if a > b => {
                e.push(format!("field {:?} has min > max", f.name))
            }
            _ => {}
        }
    }
    for c in &def.constraints {
        match c {
            Constraint::RequiredWhen { field, when } => {
                if def.field(field).is_none() {
                    e.push(format!("constraint names unknown field {field:?}"));
                }
                typecheck_pred(def, when, &mut e);
            }
            Constraint::Deny { when, message } => {
                if message.trim().is_empty() {
                    e.push("deny constraint needs a message".into());
                }
                typecheck_pred(def, when, &mut e);
            }
        }
    }
    if let Some(p) = &def.visible_when {
        typecheck_pred(def, p, &mut e);
    }
    for v in def.views.form.iter().chain(&def.views.list) {
        if def.field(v).is_none() {
            e.push(format!("view names unknown field {v:?}"));
        }
    }
    e
}

fn value_fits(kind: &Kind, v: &Value) -> bool {
    match (kind, v) {
        (Kind::Text { .. } | Kind::Phone | Kind::Date | Kind::Ref { .. }, Value::String(_)) => true,
        (Kind::Int { .. } | Kind::Money, Value::Number(n)) => n.is_i64(),
        (Kind::Bool, Value::Bool(_)) => true,
        (Kind::Enum { values }, Value::String(s)) => values.contains(s),
        _ => false,
    }
}

fn typecheck_pred(def: &TypeDef, p: &Pred, e: &mut Vec<String>) {
    match p {
        Pred::Cmp { field, op, value } => match def.field(field) {
            None => e.push(format!("predicate names unknown field {field:?}")),
            Some(f) => {
                let ordered = matches!(op, Op::Gt | Op::Ge | Op::Lt | Op::Le);
                if ordered && !matches!(f.kind, Kind::Int { .. } | Kind::Money | Kind::Date) {
                    e.push(format!("{op:?} on non-ordered field {field:?}"));
                }
                let fits = match (op, value) {
                    (Op::In, Value::Array(items)) => items.iter().all(|v| value_fits(&f.kind, v)),
                    (Op::In, _) => false,
                    (_, v) => value_fits(&f.kind, v),
                };
                if !fits {
                    e.push(format!("value {value} does not fit field {field:?}"));
                }
            }
        },
        Pred::IsSet { field } | Pred::ActorIs { field } => {
            if def.field(field).is_none() {
                e.push(format!("predicate names unknown field {field:?}"));
            }
        }
        Pred::And { all } => all.iter().for_each(|q| typecheck_pred(def, q, e)),
        Pred::Or { any } => any.iter().for_each(|q| typecheck_pred(def, q, e)),
        Pred::Not { not } => typecheck_pred(def, not, e),
    }
}

fn cmp(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_i64()?.partial_cmp(&y.as_i64()?),
        (Value::String(x), Value::String(y)) => Some(x.cmp(y)),
        (Value::Bool(x), Value::Bool(y)) => Some(x.cmp(y)),
        _ => None,
    }
}

pub fn eval(p: &Pred, data: &Value, actor_id: Option<&str>) -> bool {
    use std::cmp::Ordering::*;
    match p {
        Pred::Cmp { field, op, value } => {
            let Some(v) = data.get(field).filter(|v| !v.is_null()) else {
                return false;
            };
            match op {
                Op::In => value.as_array().is_some_and(|a| a.contains(v)),
                Op::Eq => v == value,
                Op::Ne => v != value,
                _ => match (cmp(v, value), op) {
                    (Some(o), Op::Gt) => o == Greater,
                    (Some(o), Op::Ge) => o != Less,
                    (Some(o), Op::Lt) => o == Less,
                    (Some(o), Op::Le) => o != Greater,
                    _ => false,
                },
            }
        }
        Pred::IsSet { field } => data.get(field).is_some_and(|v| !v.is_null() && v != ""),
        Pred::And { all } => all.iter().all(|q| eval(q, data, actor_id)),
        Pred::Or { any } => any.iter().any(|q| eval(q, data, actor_id)),
        Pred::Not { not } => !eval(not, data, actor_id),
        Pred::ActorIs { field } => {
            actor_id.is_some_and(|a| data.get(field).and_then(Value::as_str) == Some(a))
        }
    }
}

/// Field errors for one record against its type (DB-free checks).
/// `may` answers whether the actor holds a permission.
pub fn validate(def: &TypeDef, data: &Value, may: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut e = Vec::new();
    let Some(obj) = data.as_object() else {
        return vec![("".into(), "record data must be an object".into())];
    };
    for k in obj.keys() {
        if def.field(k).is_none() {
            e.push((k.clone(), "unknown field".into()));
        }
    }
    for f in &def.fields {
        let v = obj.get(&f.name).filter(|v| !v.is_null());
        match v {
            None if f.required => e.push((f.name.clone(), "required".into())),
            None => {}
            Some(v) => {
                if !value_fits(&f.kind, v) {
                    e.push((f.name.clone(), "wrong type or value".into()));
                    continue;
                }
                match (&f.kind, v) {
                    (Kind::Text { max: Some(m) }, Value::String(s)) if s.chars().count() > *m => {
                        e.push((f.name.clone(), format!("longer than {m}")))
                    }
                    (Kind::Int { min, max }, Value::Number(n)) => {
                        let n = n.as_i64().unwrap_or_default();
                        if min.is_some_and(|m| n < m) || max.is_some_and(|m| n > m) {
                            e.push((f.name.clone(), "out of range".into()));
                        }
                    }
                    (Kind::Money, Value::Number(n)) if n.as_i64().is_some_and(|n| n < 0) => {
                        e.push((f.name.clone(), "negative amount".into()))
                    }
                    _ => {}
                }
                if let Some(p) = &f.write_perm
                    && !may(p)
                {
                    e.push((f.name.clone(), format!("needs permission {p}")));
                }
            }
        }
    }
    for c in &def.constraints {
        match c {
            Constraint::RequiredWhen { field, when } => {
                if eval(when, data, None) && !eval(&Pred::IsSet { field: field.clone() }, data, None) {
                    e.push((field.clone(), "required in this case".into()));
                }
            }
            Constraint::Deny { when, message } => {
                if eval(when, data, None) {
                    e.push(("".into(), message.clone()));
                }
            }
        }
    }
    e
}

/// The JSON Schema the dashboard form and the agent tool would use, with the
/// same `x-*` annotations compiled entities carry.
pub fn json_schema(def: &TypeDef) -> Value {
    let mut props = serde_json::Map::new();
    for f in &def.fields {
        let mut s = match &f.kind {
            Kind::Text { max } => serde_json::json!({"type": "string", "maxLength": max}),
            Kind::Int { min, max } => serde_json::json!({"type": "integer", "minimum": min, "maximum": max}),
            Kind::Money => serde_json::json!({"type": "integer", "minimum": 0, "x-money": "rial"}),
            Kind::Bool => serde_json::json!({"type": "boolean"}),
            Kind::Date => serde_json::json!({"type": "string", "format": "date"}),
            Kind::Enum { values } => serde_json::json!({"type": "string", "enum": values}),
            Kind::Phone => serde_json::json!({"type": "string", "format": karb_core::sdk::PHONE}),
            Kind::Ref { target } => serde_json::json!({"type": "string", "x-ref": target}),
        };
        let o = s.as_object_mut().expect("object");
        o.retain(|_, v| !v.is_null());
        o.insert("x-label".into(), Value::String(f.label.clone()));
        if f.personal {
            o.insert("x-personal".into(), Value::Bool(true));
        }
        props.insert(f.name.clone(), s);
    }
    let required: Vec<&str> = def.fields.iter().filter(|f| f.required).map(|f| f.name.as_str()).collect();
    serde_json::json!({
        "type": "object",
        "title": def.label,
        "properties": props,
        "required": required,
        "additionalProperties": false,
        "x-order": def.views.form,
    })
}

// ---- metrics ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "agg", rename_all = "snake_case")]
pub enum Agg {
    Count,
    Sum { field: String },
    Avg { field: String },
    /// Share of the filtered rows that also match `num`, in per-mille.
    Ratio { num: Pred },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDef {
    pub name: String,
    pub of: String,
    #[serde(flatten)]
    pub agg: Agg,
    #[serde(default)]
    pub filter: Option<Pred>,
    /// Keep rows whose `date_field` is within the last `days` days of `today`.
    #[serde(default)]
    pub window: Option<Window>,
    #[serde(default)]
    pub group_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Window {
    pub date_field: String,
    pub days: u32,
}

pub fn typecheck_metric(m: &MetricDef, types: &BTreeMap<String, TypeDef>) -> Vec<String> {
    let mut e = Vec::new();
    let Some(def) = types.get(&m.of) else {
        return vec![format!("metric over unknown type {:?}", m.of)];
    };
    let numeric = |f: &str, e: &mut Vec<String>| match def.field(f).map(|f| &f.kind) {
        Some(Kind::Int { .. } | Kind::Money) => {}
        Some(_) => e.push(format!("{f:?} is not numeric")),
        None => e.push(format!("unknown field {f:?}")),
    };
    match &m.agg {
        Agg::Count => {}
        Agg::Sum { field } | Agg::Avg { field } => numeric(field, &mut e),
        Agg::Ratio { num } => typecheck_pred(def, num, &mut e),
    }
    if let Some(p) = &m.filter {
        typecheck_pred(def, p, &mut e);
    }
    if let Some(w) = &m.window
        && !matches!(def.field(&w.date_field).map(|f| &f.kind), Some(Kind::Date))
    {
        e.push(format!("window field {:?} is not a date", w.date_field));
    }
    if let Some(g) = &m.group_by
        && def.field(g).is_none()
    {
        e.push(format!("group_by names unknown field {g:?}"));
    }
    e
}

/// `{group: value}`; the single group is `""` without `group_by`.
pub fn eval_metric(m: &MetricDef, rows: &[Value], today: &str) -> BTreeMap<String, i64> {
    let since = m.window.as_ref().map(|w| days_before(today, w.days));
    let mut groups: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for r in rows {
        if m.filter.as_ref().is_some_and(|p| !eval(p, r, None)) {
            continue;
        }
        if let (Some(w), Some(since)) = (&m.window, &since) {
            match r.get(&w.date_field).and_then(Value::as_str) {
                Some(d) if d >= since.as_str() && d <= today => {}
                _ => continue,
            }
        }
        let key = m
            .group_by
            .as_ref()
            .map(|g| r.get(g).map(|v| v.as_str().map(str::to_owned).unwrap_or(v.to_string())).unwrap_or_default())
            .unwrap_or_default();
        groups.entry(key).or_default().push(r);
    }
    let num = |r: &Value, f: &str| r.get(f).and_then(Value::as_i64).unwrap_or(0);
    groups
        .into_iter()
        .map(|(k, rs)| {
            let v = match &m.agg {
                Agg::Count => rs.len() as i64,
                Agg::Sum { field } => rs.iter().map(|r| num(r, field)).sum(),
                Agg::Avg { field } => rs.iter().map(|r| num(r, field)).sum::<i64>() / rs.len().max(1) as i64,
                Agg::Ratio { num } => {
                    rs.iter().filter(|r| eval(num, r, None)).count() as i64 * 1000 / rs.len().max(1) as i64
                }
            };
            (k, v)
        })
        .collect()
}

/// `YYYY-MM-DD` minus `days` (civil-from-days; no date library needed).
pub fn days_before(date: &str, days: u32) -> String {
    let p: Vec<i64> = date.split('-').filter_map(|s| s.parse().ok()).collect();
    let (y, m, d) = (p[0], p[1], p[2]);
    let n = days_from_civil(y, m, d) - days as i64;
    let (y, m, d) = civil_from_days(n);
    format!("{y:04}-{m:02}-{d:02}")
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ---- command composition ----------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroDef {
    pub name: String,
    pub params: Vec<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub command: String,
    /// Strings of the form `"${param}"` are replaced whole; nothing else is evaluated.
    pub input: Value,
}

fn placeholders(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            if let Some(p) = s.strip_prefix("${").and_then(|s| s.strip_suffix('}')) {
                out.push(p.to_owned());
            }
        }
        Value::Array(a) => a.iter().for_each(|v| placeholders(v, out)),
        Value::Object(o) => o.values().for_each(|v| placeholders(v, out)),
        _ => {}
    }
}

pub fn typecheck_macro(m: &MacroDef, commands: &HashSet<String>) -> Vec<String> {
    let mut e = Vec::new();
    for s in &m.steps {
        if !commands.contains(&s.command) {
            e.push(format!("unknown command {:?}", s.command));
        }
        let mut ps = Vec::new();
        placeholders(&s.input, &mut ps);
        for p in ps {
            if !m.params.contains(&p) {
                e.push(format!("step {:?} uses undeclared parameter {p:?}", s.command));
            }
        }
    }
    e
}

fn fill(v: &Value, args: &BTreeMap<String, Value>) -> Value {
    match v {
        Value::String(s) => s
            .strip_prefix("${")
            .and_then(|s| s.strip_suffix('}'))
            .and_then(|p| args.get(p).cloned())
            .unwrap_or_else(|| v.clone()),
        Value::Array(a) => Value::Array(a.iter().map(|v| fill(v, args)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), fill(v, args))).collect()),
        _ => v.clone(),
    }
}

pub fn expand(m: &MacroDef, args: &BTreeMap<String, Value>) -> Vec<(String, Value)> {
    m.steps.iter().map(|s| (s.command.clone(), fill(&s.input, args))).collect()
}
