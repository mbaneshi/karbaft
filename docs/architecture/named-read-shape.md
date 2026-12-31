# The named read: the shape (names and types only)

Draft for `modular`, then F. No code. One thing for two uses: a section of the dashboard, and the fields one module gives another.

```rust
pub struct NamedRead {
    pub name: &'static str,   // "<module>.<name>"
    pub right: &'static str,  // asked of a person before `load` runs
    pub filters: &'static [&'static str],
    pub max_limit: u32,
    pub parts: &'static [Part],
    /// What another module may read: fields of one `Rows` part. None: nothing.
    pub gives: Option<Gives>,
    pub load: ReadLoader,
}

pub enum Part {
    Rows { key: &'static str, fields: &'static [&'static str] },
    Value { key: &'static str, fields: &'static [&'static str] },
}

pub struct Gives { pub part: &'static str, pub fields: &'static [&'static str] }

pub struct Asked { pub filters: BTreeMap<String, Value>, pub limit: u32 }

pub type ReadLoader = for<'a> fn(&'a mut Read, Asked) -> ReadFuture<'a>;
// gives one object, a key for each part
```

- A module says `m.named_read(NamedRead { .. })`. Owner: the named read's merge (`mcp`).
- A simple read is one part.
- The dashboard's door is an address of `Who::Person`: the module's switch, the right, the filters and the limit are asked before `load`.
- The door between modules (`modular`, built on top) runs the same `load` and hands over only `gives`: the listed fields of that part, nothing else.
- The start refuses: a `gives` that names no `Rows` part or a field the part has not; a filter or field that is not an identifier; a name not under the module.
- `load` reads through `Read` on the query-only pool, with the module's own records. It writes nothing.

## Open

1. Between modules, whose right is asked: the caller's person, or none because the module declared what it gives? Proposed: none for the person, the start records who reads whom (`reads` in `module.toml`).
2. Does a block's source (`SourceDecl`) become a named read with one part? Not in this merge.
