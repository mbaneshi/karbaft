mod support;

use karb_docs::{Document, Kind, Limits, Note, Pages, Refusal, extract};
use lopdf::dictionary;
use support::*;

fn read(bytes: &[u8]) -> Result<Document, Refusal> {
    extract(bytes, Kind::Pdf, &Limits::default())
}

/// Glyphs given left to right on screen, written to the file in that order.
fn on_screen(glyphs: &[&'static str]) -> Vec<Placed> {
    glyphs
        .iter()
        .enumerate()
        .map(|(i, g)| (*g, 100.0 + 5.0 * i as f64))
        .collect()
}

fn line(placed: Vec<Placed>) -> String {
    read(&pdf(&[vec![placed]])).unwrap().text
}

/// «سلام دنیا» as the joined shapes, in reading order; lam-alef is one glyph.
const SHAPES: [&str; 8] = [
    "\u{FEB3}", "\u{FEFC}", "\u{FEE1}", " ", "\u{FEA9}", "\u{FEE7}", "\u{FBFF}", "\u{FE8E}",
];

fn screen_order() -> Vec<&'static str> {
    SHAPES.iter().rev().copied().collect()
}

/// Why the order is rebuilt at all: the library alone hands back a line stored
/// in screen order backwards.
#[test]
fn pdf_extract_alone_returns_screen_order_persian_reversed() {
    let file = pdf(&[vec![on_screen(&screen_order())]]);
    let raw = pdf_extract::extract_text_from_mem(&file).unwrap();
    assert!(!raw.contains("سلام"), "{raw:?}");
    let reversed: String = screen_order().concat();
    assert!(raw.contains(&reversed), "{raw:?}");
}

#[test]
fn persian_shapes_stored_in_screen_order_are_read_in_reading_order() {
    assert_eq!(line(on_screen(&screen_order())), "سلام دنیا");
}

#[test]
fn persian_stored_in_reading_order_at_right_to_left_positions_reads_the_same() {
    let placed = ["س", "ل", "ا", "م", " ", "د", "ن", "ی", "ا"]
        .iter()
        .enumerate()
        .map(|(i, g)| (*g, 300.0 - 5.0 * i as f64))
        .collect();
    assert_eq!(line(placed), "سلام دنیا");
}

#[test]
fn a_gap_is_a_space_when_no_space_glyph_was_written() {
    let placed = vec![("ما", 122.0), ("با", 110.0)];
    assert_eq!(line(placed), "ما با");
}

#[test]
fn numbers_latin_and_brackets_inside_persian_keep_their_direction() {
    // Typed: «کد ۱۴۰۵/۱۰ (KB 2) است»
    let screen = [
        "ت", "س", "ا", " ", "(", "K", "B", " ", "2", ")", " ", "۱", "۴", "۰", "۵", "/", "۱", "۰",
        " ", "د", "ک",
    ];
    assert_eq!(line(on_screen(&screen)), "کد ۱۴۰۵/۱۰ (KB 2) است");
}

#[test]
fn persian_inside_an_english_line_is_turned_and_english_is_not() {
    let screen = ["N", "a", "m", "e", ":", " ", "ی", "ل", "ع"];
    assert_eq!(line(on_screen(&screen)), "Name: علی");
    assert_eq!(line(on_screen(&["P", "a", "i", "d"])), "Paid");
}

#[test]
fn lines_and_pages_stay_apart_and_the_page_limit_cuts() {
    let file = pdf(&[
        vec![on_screen(&["a", "b"]), on_screen(&["c"])],
        vec![on_screen(&["d"])],
    ]);
    assert_eq!(read(&file).unwrap().text, "ab\nc\nd");
    let limits = Limits {
        max_pages: 1,
        ..Limits::default()
    };
    let got = extract(&file, Kind::Pdf, &limits).unwrap();
    assert_eq!((got.text.as_str(), got.truncated), ("ab\nc", true));
    let limits = Limits {
        max_output_chars: 1,
        ..Limits::default()
    };
    let got = extract(&file, Kind::Pdf, &limits).unwrap();
    assert_eq!((got.text.as_str(), got.truncated), ("a", true));
}

#[test]
fn a_scan_with_no_text_says_so() {
    assert_eq!(read(&scanned_pdf()), Err(Refusal::NoTextLayer));
}

#[test]
fn a_password_protected_pdf_is_refused() {
    assert_eq!(read(&locked_pdf()), Err(Refusal::Protected));
}

#[test]
fn a_compression_bomb_is_refused() {
    let file = bomb_pdf(8 << 20);
    assert!(file.len() < 64 * 1024);
    let limits = Limits {
        max_unpacked_bytes: 1 << 20,
        ..Limits::default()
    };
    assert_eq!(
        extract(&file, Kind::Pdf, &limits),
        Err(Refusal::UnpacksTooLarge)
    );
}

#[test]
fn files_that_would_overflow_the_stack_are_refused() {
    assert_eq!(read(&self_drawing_pdf()), Err(Refusal::Unreadable));
    assert_eq!(read(&looping_parent_pdf()), Err(Refusal::Unreadable));
}

#[test]
fn a_damaged_pdf_never_takes_the_caller_down() {
    let good = pdf(&[vec![on_screen(&["a", "b"])]]);
    for cut in (0..good.len()).step_by(37) {
        let _ = read(&good[..cut]);
        let mut bent = good.clone();
        bent[cut] ^= 0x55;
        let _ = read(&bent);
    }
}

#[test]
fn percentages_and_number_ranges_in_persian() {
    // Typed: «۵۰٪ از ۱۰ - ۲۰»
    let screen = [
        "۲", "۰", " ", "-", " ", "۱", "۰", " ", "ز", "ا", " ", "۵", "۰", "٪",
    ];
    assert_eq!(line(on_screen(&screen)), "۵۰٪ از ۱۰ - ۲۰");
}

/// Browsers write widths as `first last width` and a default of zero; the
/// library skips that form, which breaks words apart.
#[test]
fn widths_given_as_ranges_are_honoured() {
    let file = pdf(&[vec![on_screen(&["a", "b", "c", "d"])]]);
    let mut doc = lopdf::Document::load_mem(&file).unwrap();
    for object in doc.objects.values_mut() {
        if let Ok(font) = object.as_dict_mut()
            && font.has(b"DW")
        {
            font.set("DW", 0);
            font.set("W", vec![1.into(), 4.into(), 500.into()]);
        }
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert_eq!(read(&bytes).unwrap().text, "abcd");
}

#[test]
fn a_shaped_vowel_mark_stays_on_its_letter() {
    // «کلاً» with the fathatan written as its isolated shape, to the left.
    let placed = vec![
        ("\u{FE70}", 100.0),
        ("ا", 100.0),
        ("ل", 105.0),
        ("ک", 110.0),
    ];
    assert_eq!(line(placed), "کلا\u{64B}");
}

#[test]
fn a_mark_left_of_its_letter_does_not_fall_on_the_space() {
    // «ب کلاً»: the fathatan starts just inside the space before lam-alef.
    let placed = vec![
        ("\u{64B}", 104.5),
        ("\u{FEFC}", 105.0),
        ("ک", 110.0),
        (" ", 100.0),
        ("ب", 95.0),
        ("\0", 96.0),
    ];
    assert_eq!(line(placed), "کلا\u{64B} ب");
}

/// A Type3 font in 2048 units, as browsers write variable fonts: taken for
/// thousandths, every glyph would cover the gap between two words.
#[test]
fn type3_widths_are_measured_in_the_fonts_own_units() {
    use lopdf::{Object, Stream, dictionary};

    let file = pdf(&[vec![vec![("a", 10.0)]]]);
    let mut doc = lopdf::Document::load_mem(&file).unwrap();
    let cmap = b"1 begincodespacerange <00> <FF> endcodespacerange
        3 beginbfchar <61> <0061> <62> <0062> <63> <0063> endbfchar";
    let cmap = doc.add_object(Stream::new(dictionary! {}, cmap.to_vec()));
    let matrix = Object::Real(1.0 / 2048.0);
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type3",
        "FontMatrix" => vec![matrix.clone(), 0.into(), 0.into(), matrix, 0.into(), 0.into()],
        "FontBBox" => vec![0.into(), 0.into(), 2048.into(), 2048.into()],
        "CharProcs" => dictionary! {},
        "Encoding" => dictionary! {
            "Type" => "Encoding",
            "Differences" => vec![97.into(), "a".into(), "b".into(), "c".into()],
        },
        "FirstChar" => 97, "LastChar" => 99,
        "Widths" => vec![1024.into(), 1024.into(), 1024.into()],
        "ToUnicode" => cmap,
    });
    let page = doc.get_pages()[&1];
    let content = b"BT /F3 10 Tf 1 0 0 1 100 700 Tm (ab) Tj 1 0 0 1 113 700 Tm (c) Tj ET";
    let content = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));
    let page = doc.get_dictionary_mut(page).unwrap();
    page.set("Contents", content);
    page.set(
        "Resources",
        dictionary! { "Font" => dictionary! { "F3" => font } },
    );
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert_eq!(read(&bytes).unwrap().text, "ab c");
}

#[test]
fn the_pages_read_and_the_pages_there_are_are_told() {
    let page = || vec![on_screen(&["a", "b", "c", "d"])];
    let file = pdf(&[page(), page(), page(), page(), page()]);
    let read_with = |limits: Limits| extract(&file, Kind::Pdf, &limits).unwrap();
    let all = read_with(Limits::default());
    assert_eq!(all.pages, Some(Pages { read: 5, total: 5 }));
    assert!(!all.truncated);
    // The character ceiling ends the reading inside the third page.
    let cut = read_with(Limits {
        max_output_chars: 12,
        ..Limits::default()
    });
    assert!(cut.truncated);
    assert_eq!(cut.pages, Some(Pages { read: 3, total: 5 }));
    let paged = read_with(Limits {
        max_pages: 2,
        ..Limits::default()
    });
    assert!(paged.truncated);
    assert_eq!(paged.pages, Some(Pages { read: 2, total: 5 }));
}

#[test]
fn a_text_file_has_no_pages() {
    let got = extract(b"abc", Kind::Text, &Limits::default()).unwrap();
    assert_eq!(got.pages, None);
}

/// A file of text pages with a scanned page, a blank one and another scan.
fn mixed() -> Vec<u8> {
    use lopdf::{Object, Stream, dictionary};

    let page = || vec![on_screen(&["a", "b"])];
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(), page(), page(), page()])).unwrap();
    let image = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Image", "Width" => 8, "Height" => 8,
            "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
        },
        (0..=255u8).collect(),
    ));
    let drawn = b"q 500 0 0 700 40 60 cm /Im0 Do Q".to_vec();
    for (number, content) in [(2, drawn.clone()), (3, Vec::new()), (4, drawn)] {
        let id = doc.get_pages()[&number];
        let content = doc.add_object(Stream::new(dictionary! {}, content));
        let resources = dictionary! { "XObject" => dictionary! { "Im0" => image } };
        let page = doc.get_dictionary_mut(id).unwrap();
        page.set("Contents", content);
        page.set("Resources", Object::Dictionary(resources));
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn pages_that_are_pictures_are_counted_and_said() {
    let got = read(&mixed()).unwrap();
    assert_eq!(got.text, "ab");
    assert_eq!(got.notes, [Note::PicturePages(2)]);
    assert_eq!(got.notes[0].persian(), "۲ صفحه عکس بود و خوانده نشد.");
    let plain = read(&pdf(&[vec![on_screen(&["a"])]])).unwrap();
    assert_eq!(plain.notes, []);
}

/// `base`'s first page drawn by `content`, with its font and a picture.
fn redrawn(content: &[u8]) -> Vec<u8> {
    use lopdf::{Object, Stream, dictionary};

    let base = pdf(&[vec![on_screen(&["a", "b", "c"])]]);
    let mut doc = lopdf::Document::load_mem(&base).unwrap();
    let image = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Image", "Width" => 8, "Height" => 8,
            "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
        },
        (0..=255u8).collect(),
    ));
    let page = doc.get_pages()[&1];
    let content = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));
    let resources = doc
        .get_dictionary(page)
        .unwrap()
        .get(b"Resources")
        .and_then(Object::as_reference)
        .unwrap();
    doc.get_dictionary_mut(resources)
        .unwrap()
        .set("XObject", dictionary! { "Im0" => image });
    doc.get_dictionary_mut(page)
        .unwrap()
        .set("Contents", content);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

/// A stamp typed over a scanned page: the page is read, the scan's words are
/// not, and that is said.
#[test]
fn a_read_page_that_holds_a_picture_says_its_words_are_not_read() {
    let file = redrawn(b"q 500 0 0 700 40 60 cm /Im0 Do Q BT /F1 10 Tf 100 700 Td <0001> Tj ET");
    let got = read(&file).unwrap();
    assert_eq!(got.text, "a");
    assert_eq!(got.notes, [Note::PictureText]);
    assert_eq!(got.notes[0].persian(), "نوشته‌های داخل عکس خوانده نمی‌شود.");
}

/// `\'` and `"` show a line of text too.
#[test]
fn lines_shown_with_the_quote_operators_are_read() {
    let file = redrawn(b"BT /F1 10 Tf 14 TL 100 700 Td <0001> Tj <0002> ' 0 0 <0003> \" ET");
    assert_eq!(read(&file).unwrap().text, "a\nb\nc");
    let only = redrawn(b"BT /F1 10 Tf 14 TL 100 700 Td <0002> ' ET");
    assert_eq!(read(&only).unwrap().text, "b");
}

/// The data of a stream starts where the loader says it does: after any
/// spaces or tabs and one line end, `\r\n`, `\n` or `\r`.
#[test]
fn a_compression_bomb_is_counted_however_its_stream_line_ends() {
    let file = bomb_pdf(8 << 20);
    let marker = b"stream\n";
    let at = (0..file.len())
        .find(|&i| file[i..].starts_with(marker) && file[i + marker.len()] == 0x78)
        .unwrap();
    let limits = Limits {
        max_unpacked_bytes: 1 << 20,
        ..Limits::default()
    };
    for blank in ["", " ", "\t", "   ", " \t \t"] {
        for end in ["\n", "\r\n", "\r"] {
            let mut bent = file[..at].to_vec();
            bent.extend_from_slice(format!("stream{blank}{end}").as_bytes());
            bent.extend_from_slice(&file[at + marker.len()..]);
            assert_eq!(
                extract(&bent, Kind::Pdf, &limits),
                Err(Refusal::UnpacksTooLarge),
                "{blank:?} {end:?}"
            );
        }
    }
}

#[test]
fn a_pdf_that_only_mentions_encryption_is_read() {
    let file = pdf(&[vec![on_screen(&["a", "b"])]]);
    let mut doc = lopdf::Document::load_mem(&file).unwrap();
    doc.add_object(dictionary! {
        "Note" => lopdf::Object::string_literal("the /Encrypt key, /Encrypt 5"),
        "EncryptMetadata" => dictionary! {},
    });
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert_eq!(read(&bytes).unwrap().text, "ab");
}

/// A file that opens with an empty password is still a protected file,
/// however its trailer spells the name.
#[test]
fn a_protected_pdf_is_known_by_an_escaped_name_too() {
    let file = unlocked_but_encrypted_pdf();
    assert_eq!(read(&file), Err(Refusal::Protected));
    let at = file.windows(8).rposition(|w| w == b"/Encrypt").unwrap();
    let mut bent = file[..at].to_vec();
    bent.extend_from_slice(b"/Encr#79pt % a comment\n ");
    bent.extend_from_slice(&file[at + 8..]);
    assert_eq!(read(&bent), Err(Refusal::Protected));
}
