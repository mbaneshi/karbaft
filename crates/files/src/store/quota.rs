//! `storage_quota`: limits set by hand.

/// A subject's own limit.
pub const LIMIT: &str = "SELECT max_bytes FROM storage_quota WHERE subject_id = ?";

/// Why here: insert or change by the subject. The event is `storage.quota_set`, in the same transaction.
pub const SET: &str =
    "INSERT INTO storage_quota (subject_id, max_bytes, updated_at) VALUES (?, ?, ?)
             ON CONFLICT (subject_id) DO UPDATE SET max_bytes = excluded.max_bytes,
                                                    updated_at = excluded.updated_at";
