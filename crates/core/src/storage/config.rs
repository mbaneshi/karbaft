//! `[storage]` in the site config.

use serde::Deserialize;
use std::path::PathBuf;

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    /// Files under `local_dir` (default `<data_dir>/storage`); on-prem.
    #[default]
    Local,
    /// An S3-compatible bucket (`[storage.s3]`), e.g. ArvanCloud.
    S3,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct StorageConfig {
    pub backend: Backend,
    pub local_dir: Option<PathBuf>,
    pub s3: Option<S3Config>,
    /// A subject's quota unless one is set for it.
    pub default_quota_bytes: u64,
    /// The largest single file.
    pub max_file_bytes: u64,
    /// The preferred multipart part size (raised when a file would need
    /// more than 10,000 parts; never below S3's 5 MiB minimum).
    pub part_size_bytes: u64,
    /// The cap for the server-side path (small files the server processes).
    pub max_small_bytes: u64,
    /// All files of the site together (every subject and kind, unfinished
    /// uploads included); uploads past it are refused. 0 (the default) = no cap.
    pub site_cap_bytes: u64,
}

impl Default for StorageConfig {
    fn default() -> Self {
        StorageConfig {
            backend: Backend::Local,
            local_dir: None,
            s3: None,
            default_quota_bytes: GIB,
            max_file_bytes: 5 * GIB,
            part_size_bytes: 16 * MIB,
            max_small_bytes: 10 * MIB,
            site_cap_bytes: 0,
        }
    }
}

/// `[storage.s3]`. The secret key lives in a file, never in the config.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct S3Config {
    /// e.g. the provider's regional endpoint.
    pub endpoint: url::Url,
    pub bucket: String,
    #[serde(default = "default_region")]
    pub region: String,
    pub access_key: String,
    pub secret_key_file: PathBuf,
    /// `https://endpoint/bucket/key` (true) or `https://bucket.endpoint/key`.
    #[serde(default = "yes")]
    pub path_style: bool,
}

fn default_region() -> String {
    "us-east-1".to_owned()
}

fn yes() -> bool {
    true
}

impl std::fmt::Debug for S3Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Config")
            .field("endpoint", &self.endpoint.as_str())
            .field("bucket", &self.bucket)
            .field("region", &self.region)
            .field("path_style", &self.path_style)
            .finish_non_exhaustive()
    }
}

impl StorageConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.part_size_bytes >= 5 * MIB && self.part_size_bytes <= 5 * GIB,
            "[storage] part_size_bytes must be between 5 MiB and 5 GiB"
        );
        anyhow::ensure!(
            self.max_file_bytes > 0 && self.max_file_bytes <= 5 * 1024 * GIB,
            "[storage] max_file_bytes must be between 1 byte and 5 TiB"
        );
        anyhow::ensure!(
            self.max_small_bytes <= 64 * MIB,
            "[storage] max_small_bytes must be at most 64 MiB"
        );
        anyhow::ensure!(
            self.backend != Backend::S3 || self.s3.is_some(),
            "[storage] backend = \"s3\" needs a [storage.s3] table"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_validate_and_s3_needs_its_table() {
        StorageConfig::default().validate().unwrap();
        let c: StorageConfig = toml::from_str("backend = \"s3\"").unwrap();
        assert!(c.validate().is_err());
        let c: StorageConfig = toml::from_str(
            "backend = \"s3\"\n[s3]\nendpoint = \"https://s3.example.ir/\"\nbucket = \"b\"\n\
             access_key = \"AK\"\nsecret_key_file = \"/k\"\n",
        )
        .unwrap();
        c.validate().unwrap();
        assert!(!format!("{c:?}").contains("AK"));
        assert!(toml::from_str::<StorageConfig>("secret = 1").is_err());
        let c: StorageConfig = toml::from_str("part_size_bytes = 1024").unwrap();
        assert!(c.validate().is_err());
    }
}
