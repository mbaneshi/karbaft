//! `storage_variant`: the sizes made of a picture.

/// The stored sizes of a picture, to delete their bytes.
pub const KEYS: &str = "SELECT blob_key FROM storage_variant WHERE object_id = ?";

/// Why here: a picture's sizes go with it. The event is the file's.
pub const REMOVE: &str = "DELETE FROM storage_variant WHERE object_id = ?";

/// Why here: insert or replace by picture and size. No event: made from the file.
pub const KEEP: &str = "INSERT OR REPLACE INTO storage_variant
                   (object_id, name, blob_key, width, height, size_bytes, content_type)
                 VALUES (?, ?, ?, ?, ?, ?, ?)";

/// The sizes of a ready picture; with `?2` only of the site's media.
pub const OF_PICTURE: &str = "SELECT v.name, v.width, v.content_type FROM storage_variant v
             JOIN storage_object o ON o.id = v.object_id
             WHERE v.object_id = ? AND o.state = 'ready' AND (o.kind = 'media' OR NOT ?)";
