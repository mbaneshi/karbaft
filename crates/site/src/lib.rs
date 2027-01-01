//! What a site stored, as a library beside the kernel. So far: the changes an
//! agent proposes to it and their approval ([`changeset`]). The pages, posts
//! and pieces themselves are still the kernel's.
//!
//! Its SQL stands in `store/`. The table `changeset` is its own (its migration
//! stays where it was, and the kernel's retention still deletes old rows);
//! `site_page` is only read here, and written through the kernel.

pub mod changeset;
mod store;
