//! The checked shape of a draft, and the refusals of a request.

use karb_core::sdk::{CommandError, Value};
use karb_module_content::claims::check_numbers;
use karb_module_content::draft::{Draft, check, source};
use karb_module_content::refusal::StartRefusal;

fn good() -> Draft {
    Draft {
        title: "جرم‌گیری دندان در یک نگاه".into(),
        body: "جرم‌گیری پاک کردن جرم از سطح دندان و کنار لثه است. ".repeat(7),
        sources: vec!["service:s1".into(), "faq_item:f1".into()],
    }
}

/// The codes of a refused draft.
fn codes(draft: Draft) -> Vec<String> {
    match check(draft) {
        Err(CommandError::Invalid(e)) => e.codes.values().cloned().collect(),
        other => panic!("not refused: {other:?}"),
    }
}

fn with_body(extra: &str) -> Draft {
    let mut d = good();
    d.body.push_str(extra);
    d
}

#[test]
fn a_good_draft_passes_and_arabic_letters_become_persian() {
    let mut d = good();
    d.title = "  \u{0643}ل\u{064A}نیک و جرم‌گیری  ".into();
    let out = check(d).unwrap();
    assert_eq!(out.title, "کلینیک و جرم‌گیری");
}

#[test]
fn prices_dates_and_counts_are_not_phone_numbers() {
    for text in [
        " قیمت ۱۲۵٬۰۰۰٬۰۰۰ ریال است.",
        " قیمت 125000000 ریال است.",
        " در ۱۴۰۵/۱۰/۰۲ ساعت ۰۸:۳۰ تا ۱۷:۰۰.",
        " هر جلسه ۳۰ دقیقه و ۲ تا ۳ جلسه.",
    ] {
        check(with_body(text)).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    }
}

#[test]
fn each_fault_is_refused_by_its_code() {
    for (extra, code) in [
        (" تماس: ۰۹۱۲۰۰۰۰۰۰۰", "content.personal_data"),
        (" تماس: 0912 000 0000", "content.personal_data"),
        (" تماس: +98 912 000 0000", "content.personal_data"),
        (" تلفن: (021) 0000-0000", "content.personal_data"),
        (" کارت 0000-0000-0000-0000", "content.personal_data"),
        (" بنویسید به a@example.ir", "content.personal_data"),
        (" تماس: [PHONE_1]", "content.placeholder"),
        (" ببینید www.example.ir", "content.link"),
        (" **ویژه**", "content.markup"),
        ("\n\n# تیتر", "content.markup"),
        (" <b>متن</b>", "content.markup"),
    ] {
        assert_eq!(codes(with_body(extra)), [code], "{extra}");
    }
}

#[test]
fn lengths_language_and_sources_are_held() {
    let mut d = good();
    d.title = "دو\nسطر در عنوان".into();
    assert_eq!(codes(d), ["content.title_length"]);
    let mut d = good();
    d.body = "کوتاه است.".into();
    assert_eq!(codes(d), ["content.body_length"]);
    let mut d = good();
    d.body = "This is English text about teeth. ".repeat(12);
    assert_eq!(codes(d), ["content.not_persian"]);
    for sources in [vec![], vec!["post:p1".into()], vec!["service".into()]] {
        let mut d = good();
        d.sources = sources;
        assert_eq!(codes(d), ["content.source_format"]);
    }
    let mut d = good();
    d.sources = vec!["faq_item:f1".into()];
    assert_eq!(codes(d), ["content.no_subject_source"]);
    assert_eq!(source("shop_product:p-1"), Some(("shop_product", "p-1")));
}

#[test]
fn an_unknown_key_is_refused() {
    let v = r#"{"title": "a", "body": "b", "sources": [], "publish": true}"#;
    assert!(serde_json::from_str::<Draft>(v).is_err());
}

/// The sample replies of the evaluation cases are drafts the check takes.
#[test]
fn the_evaluation_samples_pass_the_check() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../evals/cases/content-post.json"
    );
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut drafts = 0;
    for case in &cases {
        // A case that asks for no draft answers in words.
        let Ok(draft) = serde_json::from_str::<Draft>(case["sample"].as_str().unwrap()) else {
            continue;
        };
        drafts += 1;
        check(draft).unwrap_or_else(|e| panic!("{}: {e:?}", case["id"]));
    }
    assert!(drafts >= 8, "{drafts}");
}

#[test]
fn each_refusal_has_its_own_code_and_words() {
    let all = [
        StartRefusal::AiOff,
        StartRefusal::WorkflowOff,
        StartRefusal::MonthlyCap { cap: 10 },
        StartRefusal::WalletShort,
    ];
    for r in all {
        match CommandError::from(r) {
            CommandError::Invalid(e) => assert_eq!(e.codes[""], r.code()),
            other => panic!("{other:?}"),
        }
    }
    assert!(
        StartRefusal::MonthlyCap { cap: 10 }
            .message()
            .contains("۱۰")
    );
}

/// The numbers a draft may hold are its sources' numbers, in Persian or
/// Latin digits, with a scale word, in toman where the record holds rial.
#[test]
fn a_number_in_no_source_is_refused_by_name() {
    let records = [
        serde_json::json!({"name": "قهوه", "price": 9_500_000, "id": "77"}),
        serde_json::json!({"minutes": 30, "text": "ساعت ۹ تا ۱۷ با ۲۰٪ تخفیف"}),
    ];
    let held = "قیمت ۹۵۰ هزار تومان، یعنی ۹٬۵۰۰٬۰۰۰ ریال یا 9500000، \
                مدت ۳۰ دقیقه، ساعت 9 تا 17 با ۲۰٪ تخفیف.";
    assert!(check_numbers(&with_body(held), &records).is_ok());
    for (made_up, number) in [
        ("فقط ۹۰۰ هزار تومان.", "۹۰۰"),
        ("تخفیف ۵۰٪ دارد.", "۵۰"),
        ("قیمت ۹۵۰۰۰۰۰ تومان است.", "۹۵۰۰۰۰۰"),
        ("کد ۷۷ را بگویید.", "۷۷"),
    ] {
        let Err(CommandError::Invalid(errors)) = check_numbers(&with_body(made_up), &records)
        else {
            panic!("{made_up} passed");
        };
        assert_eq!(errors.codes["/body"], "content.unknown_number");
        assert!(errors.messages["/body"].contains(number), "{made_up}");
    }
}

/// A price in rial can look like a mobile number without its zero.
#[test]
fn a_rial_price_is_not_taken_for_a_mobile_number() {
    assert!(check(with_body("قیمت آن 9200000000 ریال است.")).is_ok());
    assert!(
        codes(with_body("با 9123456789 تماس بگیرید.")).contains(&"content.personal_data".into())
    );
}
