//! The door to a site's files: what a store of bytes must do ([`BlobStore`]),
//! safe object keys, safe names and types. The service itself, with quotas,
//! share links and pictures, is `karb-files`.

pub mod blob;
pub mod content;

pub use crate::storage_config::{Backend, S3Config, StorageConfig};
pub use blob::{BlobError, BlobKey, BlobStore, CompletedPart, Disposition, PresignedRequest};
