//! A caller known by a key.

/// What a module says of the key a call came with. The kernel loads the
/// person with the rights they hold now and acts as their agent: the key
/// never holds more than they do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyHolder {
    /// The person who made the key, by user id.
    pub person: String,
    /// The key's own id: a proposal's key begins with it.
    pub id: String,
    /// Written on every event the call makes.
    pub cause: String,
    /// The record types the key is limited to; `None` for no limit.
    pub types: Option<Vec<String>>,
    /// Whether the key also sees what is not published.
    pub unpublished: bool,
    /// The only commands the key may call; `None` for no limit.
    pub commands: Option<Vec<String>>,
    /// Commands offered beside the record ones: the module's reviewed list, of
    /// those the key was given.
    pub also: Vec<String>,
    /// Whether the key holds a share of the waiting proposals of its own.
    pub share: bool,
}
