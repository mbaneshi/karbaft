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
    /// A program with a key the module knows ([`Address::key`]): it acts as
    /// its person's agent, and only through [`Request::agent`].
    ///
    /// [`Address::key`]: super::Address::key
    /// [`Request::agent`]: super::Request::agent
    Key,
    /// A customer signed in to the site, holding this right for the call.
    /// Nobody signed in: 401, before the module's code runs. The module is
    /// given the customer's id ([`super::Request::member`]) and nothing else.
    /// A dashboard user's session is not a customer's.
    ///
    /// A paired device is a caller named for later; it is not here.
    Member(&'static str),
    /// A page for a customer that says itself what a visitor gets (F, FD-87).
    /// Signed in: as [`Who::Member`], with the right. Signed out, or a site
    /// without customer sign-in: nobody is named and no command runs; the
    /// module answers its own page. Never kept by anyone, either way, and it
    /// alone may answer a page with 401.
    MaybeMember(&'static str),
    /// A machine that signs its own request (F). The module checks the
    /// signature itself, from the headers and the bytes; it runs no command and
    /// writes its own unlogged tables only, by [`Request::write`]. A `POST`
    /// under `/v1/` that takes bytes. Every refusal is one empty 401, and a
    /// [`Refuse::Failed`] an empty 503: the server's doing, not the module's.
    ///
    /// [`Request::write`]: super::Request::write
    /// [`Refuse::Failed`]: super::Refuse::Failed
    Machine,
}

impl Who {
    pub(crate) fn names_a_right(&self) -> bool {
        match self {
            Who::Person(rights) => !rights.is_empty() && !rights.contains(&""),
            Who::Visitor(right) | Who::Member(right) | Who::MaybeMember(right) => !right.is_empty(),
            Who::Staff | Who::Anyone | Who::Key | Who::Machine => true,
        }
    }
}
