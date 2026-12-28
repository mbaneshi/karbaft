//! A file time in the program would make two builds of one commit differ.
//! The notes are embedded here as `whats_new` embeds them, with the features
//! `karb-server` asks of rust-embed.

use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../docs/releases/"]
struct Notes;

#[test]
fn an_embedded_file_carries_no_time() {
    let name = Notes::iter().next().expect("a release note");
    let meta = Notes::get(&name).expect("the note").metadata;
    assert!(matches!(meta.last_modified(), None | Some(0)));
    assert!(matches!(meta.created(), None | Some(0)));
}
