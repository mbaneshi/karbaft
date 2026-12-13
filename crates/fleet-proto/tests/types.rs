//! The provision / job / suspend / resume types and their validators.

use karb_fleet_proto::{
    JobAccepted, JobState, MAX_FREE_TEXT, ProvisionRequest, SiteJobRequest, valid_job_id,
    valid_pack, valid_release, valid_site,
};

#[test]
fn patterns_match_the_rfc() {
    // site: ^[a-z][a-z0-9-]{2,30}$
    for ok in ["d1994", "taban-clinic", "abc", &"a".repeat(31)] {
        assert!(valid_site(ok), "site refused: {ok}");
    }
    for bad in [
        "",
        "ab",
        "-x",
        "-xyz",
        "1abc",
        "A1",
        "Abc",
        "abc_d",
        "ab.c",
        "../x",
        "a/bc",
        "abc ",
        "سلام",
        &"a".repeat(32),
    ] {
        assert!(!valid_site(bad), "site accepted: {bad:?}");
    }

    // pack: ^[a-z][a-z0-9-]{1,30}$
    for ok in ["professional", "ab", "dental-2", &"p".repeat(31)] {
        assert!(valid_pack(ok), "pack refused: {ok}");
    }
    for bad in ["", "a", "-ab", "9ab", "Pro", "../x", "a.b", &"p".repeat(32)] {
        assert!(!valid_pack(bad), "pack accepted: {bad:?}");
    }

    // release: ^[a-z0-9][a-z0-9.-]{0,31}$
    for ok in [
        "stable",
        "beta",
        "0",
        "v0.12.0",
        "0.12.0-rc1",
        &"r".repeat(32),
    ] {
        assert!(valid_release(ok), "release refused: {ok}");
    }
    for bad in [
        "",
        ".",
        "..",
        "../x",
        "-beta",
        ".hidden",
        "a/b",
        "Stable",
        "a_b",
        &"r".repeat(33),
    ] {
        assert!(!valid_release(bad), "release accepted: {bad:?}");
    }

    // job id: ^[0-9a-f]{32}$
    assert!(valid_job_id("0123456789abcdef0123456789abcdef"));
    for bad in [
        "",
        "0123456789abcdef0123456789abcde",
        "0123456789abcdef0123456789abcdef0",
        "0123456789ABCDEF0123456789abcdef",
        "0123456789abcdef0123456789abcdeg",
        "../456789abcdef0123456789abcdef0",
    ] {
        assert!(!valid_job_id(bad), "job id accepted: {bad:?}");
    }

    assert_eq!(MAX_FREE_TEXT, 100);
}

#[test]
fn job_state_round_trips() {
    let s = JobState {
        job_id: "0123456789abcdef0123456789abcdef".into(),
        verb: "provision".into(),
        steps: vec!["queued".into(), "allocated".into(), "provisioned".into()],
        failed_step: Some("pack_applied".into()),
        setup_token: Some("tok".into()),
    };
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<JobState>(&json).unwrap(), s);

    // Unknown fields are tolerated, as in the other protocol types.
    let v: JobState =
        serde_json::from_str(r#"{"job_id":"x","verb":"suspend","steps":["queued"],"later":1}"#)
            .unwrap();
    assert_eq!(v.failed_step, None);
    assert_eq!(v.setup_token, None);
}

#[test]
fn setup_token_absent_serialises_without_field() {
    let s = JobState {
        job_id: "0123456789abcdef0123456789abcdef".into(),
        verb: "provision".into(),
        steps: vec!["queued".into()],
        failed_step: None,
        setup_token: None,
    };
    let v: serde_json::Value = serde_json::to_value(&s).unwrap();
    let obj = v.as_object().unwrap();
    assert!(!obj.contains_key("setup_token"));
    assert!(!obj.contains_key("failed_step"));
}

#[test]
fn requests_round_trip() {
    let p = ProvisionRequest {
        job_id: "0123456789abcdef0123456789abcdef".into(),
        site: "d1994".into(),
        pack: "professional".into(),
        release: None,
        business_name: "کلینیک «تابان»".into(),
        city: "شیراز".into(),
    };
    let json = serde_json::to_string(&p).unwrap();
    assert!(!json.contains("release"), "absent release is not sent");
    assert_eq!(serde_json::from_str::<ProvisionRequest>(&json).unwrap(), p);

    let s = SiteJobRequest {
        job_id: "0123456789abcdef0123456789abcdef".into(),
        site: "d1994".into(),
    };
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<SiteJobRequest>(&json).unwrap(), s);

    let a = JobAccepted {
        job_id: "0123456789abcdef0123456789abcdef".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    assert_eq!(serde_json::from_str::<JobAccepted>(&json).unwrap(), a);
}
