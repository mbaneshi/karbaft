mod support;

use karb_docs::{Document, Kind, Limits, Note, Refusal, detect, extract};
use support::*;

fn read(bytes: &[u8], kind: Kind) -> Result<Document, Refusal> {
    extract(bytes, kind, &Limits::default())
}

fn text(bytes: &[u8], kind: Kind) -> String {
    read(bytes, kind).unwrap().text
}

#[test]
fn detects_by_bytes_and_uses_the_name_only_for_text() {
    assert_eq!(detect(b"%PDF-1.7\n", "x.docx"), Some(Kind::Pdf));
    assert_eq!(detect(&docx(""), "x.bin"), Some(Kind::Docx));
    assert_eq!(detect(&xlsx(&[], &[("s", "")]), "x"), Some(Kind::Xlsx));
    assert_eq!(detect(&zip_of(&[("a.txt", b"a")]), "a.docx"), None);
    assert_eq!(detect("نام,تلفن".as_bytes(), "list.CSV"), Some(Kind::Text));
    assert_eq!(detect(b"<svg/>", "a.svg"), None);
    assert_eq!(detect(&[0x89, b'P', 0, 1], "a.txt"), None);
    assert_eq!(
        detect(&[0xD0, 0xCF, 0x11, 0xE0], "a.docx"),
        Some(Kind::Docx)
    );
}

#[test]
fn text_is_utf8_or_marked_utf16_and_capped() {
    assert_eq!(
        text("\u{FEFF}سلام، دنیا\n".as_bytes(), Kind::Text),
        "سلام، دنیا"
    );
    let utf16: Vec<u8> = std::iter::once(0xFEFF)
        .chain("سلام".encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(text(&utf16, Kind::Text), "سلام");
    assert_eq!(
        read(&[0xD3, 0xE1, 0xC7], Kind::Text),
        Err(Refusal::Unreadable)
    );

    let limits = Limits {
        max_output_chars: 4,
        ..Limits::default()
    };
    let got = extract("سلام دنیا".as_bytes(), Kind::Text, &limits).unwrap();
    assert_eq!((got.text.as_str(), got.truncated), ("سلام", true));

    let limits = Limits {
        max_input_bytes: 3,
        ..Limits::default()
    };
    assert_eq!(
        extract(b"abcd", Kind::Text, &limits),
        Err(Refusal::TooLarge)
    );
}

#[test]
fn docx_keeps_persian_paragraphs_tables_and_half_spaces() {
    let cell = |t| format!("<w:tc>{}</w:tc>", paragraph(t));
    let body = format!(
        "{}<w:tbl><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>{}",
        paragraph("قرارداد خدمات می\u{200C}باشد &amp; &#1777;"),
        cell("نام"),
        cell("مبلغ"),
        cell("علی"),
        cell("۱۲٬۰۰۰"),
        paragraph("پایان"),
    );
    let got = read(&docx(&body), Kind::Docx).unwrap();
    assert_eq!(
        got.text,
        "قرارداد خدمات می\u{200C}باشد & ۱\nنام\tمبلغ\nعلی\t۱۲٬۰۰۰\nپایان"
    );
    assert!(!got.truncated);
}

#[test]
fn docx_resolves_no_entity_it_declares_and_follows_nothing() {
    let xml = r#"<?xml version="1.0"?><!DOCTYPE d [<!ENTITY x SYSTEM "file:///etc/passwd">]>
<w:document><w:body><w:p><w:r><w:t>a&x;b</w:t></w:r></w:p>
<w:p><w:r><w:instrText>INCLUDETEXT "http://example.invalid"</w:instrText></w:r></w:p></w:body></w:document>"#;
    let file = zip_of(&[("word/document.xml", xml.as_bytes())]);
    assert_eq!(text(&file, Kind::Docx), "ab");
}

#[test]
fn xlsx_reads_persian_cells_by_row_over_sheets() {
    let one = r#"<row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="s"><v>1</v></c></row>
<row r="2"><c r="A2" t="inlineStr"><is><t>دریل</t></is></c><c r="C2"><v>1500000</v></c></row>"#;
    let two = r#"<row r="1"><c r="B1"><f>1+1</f><v>2</v></c></row>"#;
    let file = xlsx(&["کالا", "قیمت"], &[("فروش", one), ("دوم", two)]);
    assert_eq!(
        text(&file, Kind::Xlsx),
        "# فروش\nکالا\t\tقیمت\nدریل\t\t1500000\n# دوم\n\t2"
    );
}

#[test]
fn xlsx_stops_at_the_row_limit_and_survives_far_corners() {
    let far = r#"<row r="1"><c r="A1"><v>1</v></c></row><row r="1048576"><c r="XFD1048576"><v>2</v></c></row>"#;
    let file = xlsx(&[], &[("s", far)]);
    assert_eq!(text(&file, Kind::Xlsx), format!("1\n{}2", "\t".repeat(32)));
    let limits = Limits {
        max_rows: 1,
        ..Limits::default()
    };
    let got = extract(&file, Kind::Xlsx, &limits).unwrap();
    assert_eq!((got.text.as_str(), got.truncated), ("1", true));
}

#[test]
fn a_zip_bomb_is_refused_before_it_is_parsed() {
    let limits = Limits {
        max_unpacked_bytes: 1 << 20,
        ..Limits::default()
    };
    let big = vec![b' '; 8 << 20];
    for (name, kind) in [
        ("word/document.xml", Kind::Docx),
        ("xl/sharedStrings.xml", Kind::Xlsx),
    ] {
        let file = zip_of(&[(name, &big)]);
        assert!(file.len() < 64 * 1024);
        assert_eq!(extract(&file, kind, &limits), Err(Refusal::UnpacksTooLarge));
    }
}

#[test]
fn broken_and_protected_files_give_a_plain_sentence() {
    let good = docx(&paragraph("secret"));
    let cases: [(&[u8], Kind); 5] = [
        (&good[..good.len() / 2], Kind::Docx),
        (b"PK\x03\x04garbage", Kind::Xlsx),
        (b"%PDF-1.7\nsecret garbage", Kind::Pdf),
        (b"", Kind::Pdf),
        (b"secret", Kind::Docx),
    ];
    for (bytes, kind) in cases {
        let refusal = read(bytes, kind).unwrap_err();
        assert_eq!(refusal, Refusal::Unreadable);
        assert!(!refusal.to_string().contains("secret"));
    }
    let unclosed = zip_of(&[("word/document.xml", b"<w:document><w:body>")]);
    assert_eq!(read(&unclosed, Kind::Docx), Err(Refusal::Unreadable));
    let ole = [0xD0, 0xCF, 0x11, 0xE0, 0, 0];
    assert_eq!(read(&ole, Kind::Xlsx), Err(Refusal::Protected));
}

#[test]
fn no_time_means_a_refusal() {
    let limits = Limits {
        max_time: std::time::Duration::ZERO,
        ..Limits::default()
    };
    assert_eq!(
        extract(&docx(&paragraph("a")), Kind::Docx, &limits),
        Err(Refusal::TooSlow)
    );
}

#[test]
fn the_parts_of_a_word_file_that_are_not_read_are_said() {
    let part = |root: &str, words: &str| {
        format!(
            r#"<w:{root} xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">{}</w:{root}>"#,
            paragraph(words)
        )
    };
    let body = part("document", "body");
    let header = part("hdr", "top");
    let notes = part("footnotes", "below");
    let comments = part("comments", "aside");
    let file = zip_of(&[
        ("word/document.xml", body.as_bytes()),
        ("word/header1.xml", header.as_bytes()),
        ("word/footnotes.xml", notes.as_bytes()),
        ("word/comments.xml", comments.as_bytes()),
    ]);
    let got = read(&file, Kind::Docx).unwrap();
    assert_eq!(got.text, "body");
    assert_eq!(
        got.notes,
        [Note::HeadersFooters, Note::Footnotes, Note::Comments]
    );
    // Parts with no words of their own, as Word writes them, say nothing.
    let empty = part("footnotes", "");
    let file = zip_of(&[
        ("word/document.xml", body.as_bytes()),
        ("word/footnotes.xml", empty.as_bytes()),
    ]);
    assert_eq!(read(&file, Kind::Docx).unwrap().notes, []);
}

#[test]
fn hidden_sheets_and_rows_that_are_read_are_said() {
    let row = r#"<row r="1"><c r="A1" t="str"><v>seen</v></c></row>"#;
    let hidden = r#"<row r="2" hidden="1"><c r="A2" t="str"><v>kept</v></c></row>"#;
    let data = format!("{row}{hidden}");
    let got = read(&xlsx(&[], &[("s", &data)]), Kind::Xlsx).unwrap();
    assert!(got.text.contains("kept"));
    assert_eq!(got.notes, [Note::HiddenRows]);
    let file = xlsx(&[], &[("a", row), (r#"b" state="hidden"#, row)]);
    let got = read(&file, Kind::Xlsx).unwrap();
    assert_eq!(got.notes, [Note::HiddenSheets]);
    assert_eq!(
        read(&xlsx(&[], &[("s", row)]), Kind::Xlsx).unwrap().notes,
        []
    );
}

/// A Word or Excel file that was cut short is damaged, not of some other kind.
#[test]
fn a_cut_word_or_excel_file_is_said_to_be_damaged() {
    for (name, file) in [
        ("a.docx", docx(&paragraph("some words"))),
        ("a.XLSX", xlsx(&[], &[("s", "")])),
    ] {
        let cut = &file[..file.len() / 2];
        let kind = detect(cut, name).expect("its name says what it was");
        let got = extract(cut, kind, &Limits::default());
        assert_eq!(got, Err(Refusal::Unreadable), "{name}");
    }
    assert_eq!(detect(b"PK\x03\x04nothing", "a.zip"), None);
}

/// A zip over the size limit is named from its file name, without being opened.
#[test]
fn a_zip_over_the_size_limit_is_not_opened_to_find_its_kind() {
    let filler = vec![0; Limits::default().max_input_bytes];
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, body) in [("word/document.xml", &b""[..]), ("filler", &filler)] {
        zip.start_file(name, stored).unwrap();
        std::io::Write::write_all(&mut zip, body).unwrap();
    }
    let file = zip.finish().unwrap().into_inner();
    assert_eq!(detect(&file, "a.xlsx"), Some(Kind::Xlsx));
    assert_eq!(detect(&file, "a.bin"), None);
}
