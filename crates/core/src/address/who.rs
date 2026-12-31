//! Who may call an address.

/// Who may call an address; the kernel checks it before the module's code runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Someone signed in who holds any one of these rights.
    Person(&'static [&'static str]),
    /// Any person signed in; for what each right is checked on further in.
    Staff,
    /// Anyone, as a visitor holding this right.
    Visitor(&'static str),
    /// Anyone, with no right at all: it runs no command, it only reads.
    Anyone,
}

impl Who {
    pub(crate) fn names_a_right(&self) -> bool {
        match self {
            Who::Person(rights) => !rights.is_empty() && !rights.contains(&""),
            Who::Visitor(right) => !right.is_empty(),
            Who::Staff | Who::Anyone => true,
        }
    }
}
