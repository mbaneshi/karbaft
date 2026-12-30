//! What may stand as a cause in the log, which nothing can erase.

use karb_core::came_from::{cause, word};

const ID: &str = "0192f3a1-7c4e-7b21-9d3a-5f6e7a8b9c0d";

#[test]
fn a_cause_is_one_of_the_closed_words_and_never_an_id() {
    for raw in ["unknown", "site", "search", "social", "message"] {
        assert_eq!(cause(Some(raw)), format!("from:{raw}"));
        assert_eq!(word(raw), Some(raw));
    }
    for raw in [
        "",
        "Search",
        "from:search",
        "09121234567",
        &format!("post.{ID}"),
        &format!("notice.{ID}"),
        &format!("message.{ID}"),
        ID,
    ] {
        assert_eq!(cause(Some(raw)), "from:unknown", "{raw}");
        assert_eq!(word(raw), None, "{raw}");
    }
    assert_eq!(cause(None), "from:unknown");
}
