//! `storage_share`: links to a file, by the hash of their secret.

/// Why here: a deleted file's links close with it; the time of an earlier close is kept.
pub const CLOSE_ALL: &str =
    "UPDATE storage_share SET revoked_at = COALESCE(revoked_at, ?) WHERE object_id = ?";

/// Why here: holds the hash of a secret, never the secret; the event is in the same transaction.
pub const CREATE: &str =
    "INSERT INTO storage_share (id, object_id, token_hash, created_at, expires_at,
                                        max_downloads)
             VALUES (?, ?, ?, ?, ?, ?)";

/// A file's links, newest first.
pub const OF_FILE: &str =
    "SELECT id, object_id, created_at, expires_at, max_downloads, downloads, revoked_at
                 FROM storage_share WHERE object_id = ? ORDER BY created_at DESC";

/// The file of a link.
pub const FILE: &str = "SELECT object_id FROM storage_share WHERE id = ?";

/// Why here: closing twice keeps the first time.
pub const CLOSE: &str =
    "UPDATE storage_share SET revoked_at = COALESCE(revoked_at, ?) WHERE id = ?";

/// Why here: tests and counts one download in a single statement, so two
/// at once never pass the limit. No event: the wallet's entry is the trace.
pub const SPEND: &str = "UPDATE storage_share SET downloads = downloads + 1
             WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > ?
               AND (max_downloads IS NULL OR downloads < max_downloads)
             RETURNING id, object_id, downloads";

/// Why here: a download that could not be paid for is not spent. No event.
pub const GIVE_BACK: &str =
    "UPDATE storage_share SET downloads = downloads - 1 WHERE id = ? AND downloads > 0";

/// Why here: links gone for long, by a rule over two tables; the sweep says how
/// many. No event.
pub const SWEEP: &str = "DELETE FROM storage_share WHERE expires_at <= ?1 OR revoked_at <= ?1
               OR object_id IN (SELECT id FROM storage_object WHERE state = 'deleted' AND deleted_at <= ?1)";
