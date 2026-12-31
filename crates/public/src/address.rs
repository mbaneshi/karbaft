//! Full addresses on the site.

use url::Url;

/// `path` under the site's own address `base`, also when the site stands in a
/// folder.
pub fn url(base: &str, path: &str) -> String {
    let folder = format!("{}/", base.trim_end_matches('/'));
    let joined = Url::parse(&folder).and_then(|folder| folder.join(path));
    joined.map_or_else(|_| format!("{folder}{path}"), String::from)
}
