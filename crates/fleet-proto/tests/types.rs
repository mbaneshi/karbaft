//! The provision / job / suspend / resume types and their validators.

use karb_fleet_proto::{
    ClientDetails, DETAIL_KEYS, JobAccepted, JobState, MAX_FREE_TEXT, ProvisionRequest,
    SiteJobRequest, valid_detail, valid_job_id, valid_look, valid_pack, valid_release, valid_site,
    vars_file,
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
        failed_reason: Some("Error: vars line 2".into()),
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
        failed_reason: None,
        setup_token: None,
    };
    let v: serde_json::Value = serde_json::to_value(&s).unwrap();
    let obj = v.as_object().unwrap();
    assert!(!obj.contains_key("setup_token"));
    assert!(!obj.contains_key("failed_step"));
    assert!(!obj.contains_key("failed_reason"));
}

/// A host agent from before the reason answers a new control room.
#[test]
fn an_older_agent_answer_has_no_reason() {
    let s: JobState = serde_json::from_str(
        r#"{"job_id":"x","verb":"provision","steps":["queued"],"failed_step":"preflight"}"#,
    )
    .unwrap();
    assert_eq!(s.failed_step.as_deref(), Some("preflight"));
    assert_eq!(s.failed_reason, None);
}

/// A new host agent answers a control room from before the reason.
#[test]
fn an_older_control_room_reads_an_answer_with_a_reason() {
    #[derive(serde::Deserialize)]
    struct Before {
        job_id: String,
        failed_step: Option<String>,
    }
    let answer = serde_json::to_string(&JobState {
        job_id: "x".into(),
        verb: "provision".into(),
        steps: vec!["queued".into()],
        failed_step: Some("preflight".into()),
        failed_reason: Some("reserved name".into()),
        setup_token: None,
    })
    .unwrap();
    let old: Before = serde_json::from_str(&answer).unwrap();
    assert_eq!(old.job_id, "x");
    assert_eq!(old.failed_step.as_deref(), Some("preflight"));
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
        details: ClientDetails::default(),
        look: None,
        sample_data: false,
        primary_color: None,
        accent_color: None,
    };
    let json = serde_json::to_string(&p).unwrap();
    assert!(!json.contains("release"), "absent release is not sent");
    assert!(
        !json.contains("details") && !json.contains("look"),
        "a request without details or a look is the request an older host knows: {json}"
    );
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

fn full_details() -> ClientDetails {
    ClientDetails {
        phone: Some("۰۲۱ 0000 0000".into()),
        mobile: Some("+98 900 000 0000".into()),
        address: Some("خیابان نمونه، پلاک ۱".into()),
        map_link: Some("https://example.com/map?q=1".into()),
        instagram: Some("@example_page".into()),
        hours: Some("شنبه تا چهارشنبه ۹ تا ۱۷".into()),
        tagline: Some("لبخند شما، کار ما".into()),
    }
}

#[test]
fn a_request_from_before_details_and_look_still_reads() {
    // What a control room without these fields sends.
    let old = r#"{"job_id":"0123456789abcdef0123456789abcdef","site":"d1994","pack":"dental","business_name":"x","city":"y"}"#;
    let p: ProvisionRequest = serde_json::from_str(old).unwrap();
    assert!(p.details.is_empty());
    assert_eq!(p.look, None);
    // And one detail alone, the rest absent.
    let one = r#"{"job_id":"0123456789abcdef0123456789abcdef","site":"d1994","pack":"dental","business_name":"x","city":"y","details":{"hours":"۹ تا ۱۷"},"look":"calm"}"#;
    let p: ProvisionRequest = serde_json::from_str(one).unwrap();
    assert_eq!(
        p.details.pairs().collect::<Vec<_>>(),
        [("hours", "۹ تا ۱۷")]
    );
    assert_eq!(p.look.as_deref(), Some("calm"));
}

#[test]
fn details_and_look_round_trip_and_only_what_is_set_is_sent() {
    let p = ProvisionRequest {
        job_id: "0123456789abcdef0123456789abcdef".into(),
        site: "d1994".into(),
        pack: "dental".into(),
        release: None,
        business_name: "کلینیک نمونه".into(),
        city: "شیراز".into(),
        details: ClientDetails {
            mobile: None,
            ..full_details()
        },
        look: Some("calm".into()),
        sample_data: false,
        primary_color: None,
        accent_color: None,
    };
    let json = serde_json::to_string(&p).unwrap();
    assert!(!json.contains("mobile"), "{json}");
    assert_eq!(serde_json::from_str::<ProvisionRequest>(&json).unwrap(), p);
}

#[test]
fn detail_values_take_the_forms_a_pack_takes() {
    assert_eq!(full_details().first_invalid(), None);
    for (field, bad) in [
        ("phone", "call me"),
        ("phone", "123"),
        ("phone", "0000 0000 0000 0000 0000 0"),
        ("mobile", "0900\t0000000"),
        ("address", "خط اول\nخط دوم"),
        ("address", " "),
        ("map_link", "http://example.com/map"),
        ("map_link", "https://example.com/a b"),
        ("map_link", "https://"),
        ("instagram", "https://example.com/page"),
        ("instagram", "two words"),
        ("hours", ""),
        ("tagline", "x\u{0}y"),
        ("business_name", "not a detail"),
    ] {
        assert!(!valid_detail(field, bad), "{field}: {bad:?}");
    }
    // Each key's own length, in characters.
    for (field, max) in DETAIL_KEYS {
        let fill = match *field {
            "phone" | "mobile" => "0",
            "map_link" => "a",
            "instagram" => "a",
            _ => "ش",
        };
        let at = |n: usize| match *field {
            "map_link" => format!("https://{}", fill.repeat(n - 8)),
            // An Instagram name is 30 at most, whatever the key allows.
            "instagram" => fill.repeat(n.min(30)),
            _ => fill.repeat(n),
        };
        assert!(valid_detail(field, &at(*max)), "{field} at {max}");
        if *field != "instagram" {
            assert!(!valid_detail(field, &at(max + 1)), "{field} over {max}");
        }
    }
    assert!(!valid_detail("instagram", &"a".repeat(31)));
}

#[test]
fn look_ids() {
    for ok in ["calm", "warm-2", "ab"] {
        assert!(valid_look(ok), "{ok}");
    }
    for bad in [
        "",
        "a",
        "Calm",
        "9calm",
        "calm look",
        "default",
        "../x",
        &"a".repeat(32),
    ] {
        assert!(!valid_look(bad), "{bad}");
    }
}

#[test]
fn the_vars_file_lists_what_is_set_in_order_within_its_limit() {
    assert_eq!(
        vars_file("کلینیک نمونه", "شیراز", &ClientDetails::default()).unwrap(),
        "business_name=کلینیک نمونه\ncity=شیراز\n",
        "no details: the two lines a host has always read"
    );
    let all = vars_file("کلینیک نمونه", "شیراز", &full_details()).unwrap();
    let keys: Vec<&str> = all.lines().map(|l| l.split_once('=').unwrap().0).collect();
    assert_eq!(
        keys,
        [
            "business_name",
            "city",
            "phone",
            "mobile",
            "address",
            "map_link",
            "instagram",
            "hours",
            "tagline"
        ]
    );
    assert!(
        all.contains("\nmap_link=https://example.com/map?q=1\n"),
        "a value keeps its own `=`"
    );
    // Every value at its longest, in four-byte letters where free text is
    // allowed, is over the file's limit: refused, not cut.
    let long = ClientDetails {
        address: Some("𐎠".repeat(200)),
        map_link: Some(format!("https://{}", "ش".repeat(292))),
        hours: Some("𐎠".repeat(80)),
        tagline: Some("𐎠".repeat(100)),
        ..full_details()
    };
    assert_eq!(long.first_invalid(), None);
    assert!(vars_file(&"ش".repeat(100), &"ش".repeat(100), &long).is_none());
}
