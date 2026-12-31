//! `storage_object`: one row for each file, from the start of its upload to
//! the mark it leaves.

/// Bytes a subject holds, and bytes its open uploads have asked for.
pub const ROOM_TAKEN: &str = "SELECT
               COALESCE(SUM(CASE WHEN state = 'ready' THEN size_bytes END), 0),
               COALESCE(SUM(CASE WHEN state = 'uploading' AND created_at > ?
                                 THEN declared_bytes END), 0)
             FROM storage_object WHERE subject_id = ?";

/// Why here: the row of an upload before its bytes; the room is taken in the same
/// transaction. No event: the file is told of when it is ready.
pub const START: &str =
    "INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                         declared_bytes, state, part_size, created_at, expires_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 'uploading', ?, ?, ?)";

/// Why here: ties the row to the store's upload and the wallet's hold, which exist only after
/// the row. No event.
pub const UPLOAD_IS: &str = "UPDATE storage_object SET upload_id = ?, hold_id = ? WHERE id = ?";

/// Why here: a start that failed leaves no row, and only while no upload is tied to
/// it. No event.
pub const FORGET: &str = "DELETE FROM storage_object WHERE id = ? AND upload_id IS NULL";

/// A file that is not deleted.
pub const BY_ID: &str = "SELECT id, subject_id, kind, blob_key, filename, content_type, size_bytes, state, created_at, expires_at FROM storage_object WHERE id = ? AND state != 'deleted'";

/// What an open upload declared, and its hold.
pub const UPLOAD: &str =
    "SELECT declared_bytes, upload_id, hold_id FROM storage_object WHERE id = ?";

/// Where a file is in its life, the deleted ones too.
pub const STATE: &str = "SELECT state FROM storage_object WHERE id = ?";

/// For the event of a file that is ready.
pub const KIND: &str = "SELECT kind, content_type FROM storage_object WHERE id = ?";

/// Why here: one step of a file's life, with its event in the same transaction.
/// Only an open upload becomes a file.
pub const READY: &str =
    "UPDATE storage_object SET state = 'ready', size_bytes = ?, declared_bytes = ?,
                    upload_id = NULL, completed_at = ?
             WHERE id = ? AND state = 'uploading'";

/// Why here: one step of a file's life, with its event in the same transaction; the row stays as a mark.
/// `?3`: only from this state.
pub const DELETED: &str =
    "UPDATE storage_object SET state = 'deleted', deleted_at = ?1, upload_id = NULL
             WHERE id = ?2 AND (?3 IS NULL OR state = ?3)";

/// What an abort must give back.
pub const OPEN: &str = "SELECT upload_id, hold_id FROM storage_object WHERE id = ?";

/// Why here: as `START`, for a small file the server writes itself. No event.
pub const PUT: &str =
    "INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                         declared_bytes, state, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 'uploading', ?)";

/// A page of ready files, newest first.
pub const PAGE: &str = "SELECT id, subject_id, kind, blob_key, filename, content_type, size_bytes, state, created_at, expires_at FROM storage_object
             WHERE state = 'ready'
               AND (?1 IS NULL OR subject_id = ?1)
               AND (?2 IS NULL OR kind = ?2)
               AND (?3 IS NULL OR id < ?3)
             ORDER BY id DESC LIMIT ?4";

/// A file a link may serve.
pub const READY_BY_ID: &str = "SELECT id, subject_id, kind, blob_key, filename, content_type, size_bytes, state, created_at, expires_at FROM storage_object WHERE id = ? AND state = 'ready'";

/// Files past their time.
pub const EXPIRED: &str = "SELECT id, blob_key FROM storage_object
             WHERE state = 'ready' AND expires_at IS NOT NULL AND expires_at <= ?";

/// Uploads nobody finished.
pub const STALE: &str =
    "SELECT id, blob_key FROM storage_object WHERE state = 'uploading' AND created_at <= ?";

/// Why here: the sweep takes an old upload for itself before it touches the
/// bytes, and gives it back when it can't remove them. Marked `deleted` with an
/// `upload_id`, which nothing else leaves: so one the sweep was cut off at is
/// known. No event: the end of it has one.
pub const TAKE: &str = "UPDATE storage_object SET state = ?1, deleted_at = ?2,
                    upload_id = COALESCE(upload_id, '')
             WHERE id = ?3 AND state = ?4 AND created_at <= ?5";

/// Uploads a sweep took and was cut off at: it doesn't hold one for so long.
pub const TAKEN: &str = "SELECT id FROM storage_object
             WHERE state = 'deleted' AND upload_id IS NOT NULL AND deleted_at <= ?";

/// Why here: marks of deleted files that no link names any more; the sweep
/// says how many. No event: the deletion had one.
pub const SWEEP: &str = "DELETE FROM storage_object WHERE state = 'deleted' AND deleted_at <= ?
               AND id NOT IN (SELECT object_id FROM storage_share)";

/// Bytes held by every subject together, open uploads by what they declared.
pub const BYTES_HELD: &str = "SELECT COALESCE(SUM(CASE WHEN state = 'ready' THEN size_bytes
                                      WHEN state = 'uploading' AND created_at > ? THEN declared_bytes
                                 END), 0)
             FROM storage_object WHERE state IN ('ready', 'uploading')";

/// How many files a subject has, open uploads included.
pub const COUNT_OF: &str =
    "SELECT COUNT(*) FROM storage_object WHERE subject_id = ? AND state != 'deleted'";

/// Which files a subject has, open uploads included.
pub const IDS_OF: &str =
    "SELECT id FROM storage_object WHERE subject_id = ? AND state != 'deleted'";
