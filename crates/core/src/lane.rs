//! The two lanes a site can be in (ADR 0029). Their own file so the inbound
//! capability can say which lane it serves without needing the whole site
//! configuration; `crate::config` re-exports it.

use serde::Deserialize;

/// Which of the two lanes a site is in (ADR 0029).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Lane {
    #[default]
    Iran,
    Foreign,
}

impl TryFrom<String> for Lane {
    type Error = &'static str;

    fn try_from(word: String) -> Result<Lane, Self::Error> {
        match word.as_str() {
            "iran" => Ok(Lane::Iran),
            "foreign" => Ok(Lane::Foreign),
            _ => Err("lane must be \"iran\" or \"foreign\""),
        }
    }
}
