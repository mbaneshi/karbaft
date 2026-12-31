//! Full addresses on the site.

use karb_core::sdk::{Refuse, Site};
use url::Url;

/// The site's own address; a server always hands it over at start.
pub(crate) fn address_of(site: &Site) -> Result<String, Refuse> {
    let address = site.address.clone();
    address.ok_or_else(|| Refuse::Failed("the site's address is not known".into()))
}

/// `path` under the site's own address `base`, also when the site stands in a
/// folder.
pub fn url(base: &str, path: &str) -> String {
    let folder = format!("{}/", base.trim_end_matches('/'));
    let joined = Url::parse(&folder).and_then(|folder| folder.join(path));
    joined.map_or_else(|_| format!("{folder}{path}"), String::from)
}
