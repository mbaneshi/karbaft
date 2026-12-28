//! The dependencies a `Cargo.toml` names, in every way Cargo lets one write
//! them. Shared by the checks that hold which crate may depend on which: each
//! used to read `[dependencies]` line by line, and a dependency with a section
//! of its own (`[dependencies.karb-module-x]`) was seen by none of them.

pub struct Dependency {
    /// `dependencies`, `dev-dependencies` or `build-dependencies`, whatever
    /// target it is for.
    pub section: String,
    /// The crate, also when it is taken in under another name.
    pub name: String,
    pub optional: bool,
}

pub fn dependencies(manifest: &str) -> Vec<Dependency> {
    let mut out: Vec<Dependency> = Vec::new();
    // The section we are in, and whether it belongs to one dependency alone.
    let (mut section, mut alone) = (None, false);
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            let header = header.split(']').next().unwrap();
            let kind = ["dev-dependencies", "build-dependencies", "dependencies"]
                .into_iter()
                .find_map(|kind| {
                    let at = header.rfind(kind)?;
                    let (before, after) = (&header[..at], &header[at + kind.len()..]);
                    let ours = before.is_empty()
                        || (before.starts_with("target.") && before.ends_with('.'));
                    (ours && (after.is_empty() || after.starts_with('.'))).then_some((kind, after))
                });
            section = kind.map(|(kind, _)| kind.to_owned());
            alone = kind.is_some_and(|(_, name)| !name.is_empty());
            if let Some((kind, name)) = kind.filter(|_| alone) {
                out.push(Dependency {
                    section: kind.to_owned(),
                    name: name[1..].trim_matches('"').to_owned(),
                    optional: false,
                });
            }
            continue;
        }
        let (Some(section), Some((key, value))) = (&section, line.split_once('=')) else {
            continue;
        };
        if !alone {
            out.push(Dependency {
                section: section.clone(),
                name: key
                    .split('.')
                    .next()
                    .unwrap()
                    .trim()
                    .trim_matches('"')
                    .to_owned(),
                optional: false,
            });
        }
        let dependency = out.last_mut().unwrap();
        let written = if alone { line } else { value };
        let flat: String = written.split_whitespace().collect();
        dependency.optional |= flat.contains("optional=true");
        if let Some((_, package)) = flat.split_once("package=\"") {
            dependency.name = package.split('"').next().unwrap().to_owned();
        }
    }
    out
}
