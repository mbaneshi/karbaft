//! What may stand as a cause in the log, which nothing can erase.

use karb_core::came_from::{cause, notice_word, word};

const ID: &str = "0192f3a1-7c4e-7b21-9d3a-5f6e7a8b9c0d";

#[test]
fn a_cause_is_a_closed_word_or_one_with_an_id_of_generated_shape() {
    for (raw, stored) in [
        ("search", "from:search".to_owned()),
        ("social", "from:social".to_owned()),
        ("message", "from:message".to_owned()),
        ("site", "from:site".to_owned()),
        (&format!("post.{ID}"), format!("from:post/{ID}")),
        (&format!("notice.{ID}"), format!("from:notice/{ID}")),
    ] {
        assert_eq!(cause(Some(raw)), stored);
        assert_eq!(word(raw), Some(raw));
    }
    for raw in [
        "",
        "Search",
        "from:search",
        "09121234567",
        "post.09121234567",
        "post.",
        &format!("offer.{ID}"),
        &format!("post.{}", ID.to_uppercase()),
        &format!("notice.{ID}\"><script>"),
    ] {
        assert_eq!(cause(Some(raw)), "from:unknown", "{raw}");
        assert_eq!(word(raw), None, "{raw}");
    }
    assert_eq!(cause(None), "from:unknown");
}

#[test]
fn a_notice_to_fewer_than_ten_is_not_named() {
    assert_eq!(notice_word(ID, 9), "message");
    assert_eq!(notice_word(ID, 10), format!("notice.{ID}"));
    // A key that is not of generated shape never enters a link.
    assert_eq!(notice_word("maryam", 500), "message");
}
