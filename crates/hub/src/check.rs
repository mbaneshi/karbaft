//! Offline validation of the hub's files: no network, and no message ever
//! quotes a file's contents (the token file holds a secret).

use crate::config::Config;
use std::fmt;
use std::path::Path;

/// What the example token file holds until an operator replaces it.
pub const TOKEN_PLACEHOLDER: &str = "REPLACE_WITH_BOT_TOKEN";

#[derive(Debug, PartialEq, Eq)]
pub enum CheckError {
    ConfigUnreadable,
    ConfigMode,
    ConfigInvalid(String),
    TokenFileMissing,
    TokenFileNotRegular,
    TokenFileMode,
    TokenFileUnreadable,
    TokenEmpty,
    TokenPlaceholder,
    DbDirMissing,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::ConfigUnreadable => f.write_str("the config file cannot be read"),
            CheckError::ConfigMode => {
                f.write_str("the config file must not be readable by group or others (chmod 600)")
            }
            CheckError::ConfigInvalid(m) => write!(f, "{m}"),
            CheckError::TokenFileMissing => f.write_str("bale_token_file does not exist"),
            CheckError::TokenFileNotRegular => f.write_str("bale_token_file is not a regular file"),
            CheckError::TokenFileMode => {
                f.write_str("bale_token_file must not be readable by group or others (chmod 600)")
            }
            CheckError::TokenFileUnreadable => f.write_str("bale_token_file cannot be read"),
            CheckError::TokenEmpty => f.write_str("bale_token_file is empty"),
            CheckError::TokenPlaceholder => {
                f.write_str("bale_token_file still holds the placeholder, not a real token")
            }
            CheckError::DbDirMissing => f.write_str("the directory of db_path does not exist"),
        }
    }
}

impl std::error::Error for CheckError {}

/// Whether a file with `mode` at `path` is private enough to hold a secret.
///
/// Owner-only (no group or other bits) everywhere, with one exception: a file
/// inside `creds_dir`, the unit's `$CREDENTIALS_DIRECTORY`, may also be
/// group-readable. systemd owns that directory, scopes it to the unit, and
/// (in recent versions) hands credentials over as 0440 for the service's own
/// group. Group write/exec and any "others" bit are refused there too.
pub fn mode_ok(path: &Path, mode: u32, creds_dir: Option<&Path>) -> bool {
    let in_creds = creds_dir.is_some_and(|d| path.starts_with(d) && path != d);
    let forbidden = if in_creds { 0o037 } else { 0o077 };
    mode & forbidden == 0
}

fn private_mode(path: &Path, meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let creds = std::env::var_os("CREDENTIALS_DIRECTORY");
    mode_ok(
        path,
        meta.permissions().mode(),
        creds.as_deref().map(Path::new),
    )
}

/// Validates the config file, the token file and the database directory.
pub fn run(config_path: &Path) -> Result<Config, CheckError> {
    let meta = std::fs::metadata(config_path).map_err(|_| CheckError::ConfigUnreadable)?;
    if !private_mode(config_path, &meta) {
        return Err(CheckError::ConfigMode);
    }
    // Config errors are written to never echo file contents.
    let config = Config::load(config_path).map_err(|e| CheckError::ConfigInvalid(e.to_string()))?;
    read_token(&config)?;
    let parent = match config.db_path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    if !parent.is_dir() {
        return Err(CheckError::DbDirMissing);
    }
    Ok(config)
}

/// The bot token, trimmed, after the same file checks as [`run`].
pub fn read_token(config: &Config) -> Result<String, CheckError> {
    let path = &config.bale_token_file;
    let meta = std::fs::metadata(path).map_err(|_| CheckError::TokenFileMissing)?;
    if !meta.is_file() {
        return Err(CheckError::TokenFileNotRegular);
    }
    if !private_mode(path, &meta) {
        return Err(CheckError::TokenFileMode);
    }
    let raw = std::fs::read_to_string(path).map_err(|_| CheckError::TokenFileUnreadable)?;
    let token = raw.trim();
    if token.is_empty() {
        return Err(CheckError::TokenEmpty);
    }
    if token == TOKEN_PLACEHOLDER {
        return Err(CheckError::TokenPlaceholder);
    }
    Ok(token.to_owned())
}
