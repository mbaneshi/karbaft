/// A new time-ordered identifier (UUIDv7) as a string.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

/// The only source of identifiers for commands: reached through `Ctx`.
pub trait IdGen: Send + Sync {
    fn new_id(&self) -> String;
}

pub struct UuidV7;

impl IdGen for UuidV7 {
    fn new_id(&self) -> String {
        new_id()
    }
}
