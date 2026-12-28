//! The API's own tables hold times as the kernel stores them, and `api/keyed.rs`
//! writes that form with chrono alone. This holds the two equal.

#[test]
fn chrono_writes_the_form_the_kernel_stores() {
    for ms in [0, 1_000, 1_798_444_800_007, 253_402_300_799_999] {
        let t = chrono::DateTime::from_timestamp_millis(ms).expect("a time");
        assert_eq!(
            t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            karb_core::clock::to_db(t)
        );
    }
}
