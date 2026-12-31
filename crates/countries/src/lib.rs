//! The countries as data: one constant per `countries/<CC>/profile.toml`,
//! made at build time. Iran's rules are still code in the kernel.

/// What the program reads of one country's file.
#[derive(Debug, PartialEq, Eq)]
pub struct Profile {
    /// `country.code`.
    pub code: &'static str,
    /// `country.phone_country_code`, without the `+`.
    pub phone_country_code: &'static str,
    /// `phone.mobile`: the shape of a bare number of this country; `#` is any digit.
    pub mobile: &'static str,
    /// `phone.example`: shown when a number is refused.
    pub example: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/profiles.rs"));

/// The file behind a config's or a stored row's country code; Iran has none.
pub fn find(code: &str) -> Result<Option<&'static Profile>, String> {
    if code == "IR" {
        return Ok(None);
    }
    match ALL.iter().find(|p| p.code == code) {
        Some(p) => Ok(Some(p)),
        None => Err(format!("unknown variant `{code}`, expected {CODES}")),
    }
}
