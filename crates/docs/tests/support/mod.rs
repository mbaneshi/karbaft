//! Documents built in code: no binary fixtures, no real data.
#![allow(dead_code)]

use std::io::{Cursor, Write};

use lopdf::{Document, Object, Stream, dictionary};
use zip::write::SimpleFileOptions;

pub fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub fn docx(body: &str) -> Vec<u8> {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    zip_of(&[("word/document.xml", xml.as_bytes())])
}

pub fn paragraph(text: &str) -> String {
    format!("<w:p><w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>")
}

/// `sheets` are (name, the inside of `<sheetData>`).
pub fn xlsx(shared: &[&str], sheets: &[(&str, &str)]) -> Vec<u8> {
    let main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let mut list = String::new();
    let mut rels = String::new();
    let mut files = Vec::new();
    for (i, (name, data)) in sheets.iter().enumerate() {
        let n = i + 1;
        list += &format!(r#"<sheet name="{name}" sheetId="{n}" r:id="rId{n}"/>"#);
        rels += &format!(
            r#"<Relationship Id="rId{n}" Type="{rel}/worksheet" Target="worksheets/sheet{n}.xml"/>"#
        );
        files.push((
            format!("xl/worksheets/sheet{n}.xml"),
            format!(r#"<worksheet xmlns="{main}"><sheetData>{data}</sheetData></worksheet>"#),
        ));
    }
    rels += &format!(
        r#"<Relationship Id="rIdS" Type="{rel}/sharedStrings" Target="sharedStrings.xml"/>"#
    );
    let strings: String = shared
        .iter()
        .map(|s| format!("<si><t>{s}</t></si>"))
        .collect();
    files.push((
        "xl/workbook.xml".into(),
        format!(r#"<workbook xmlns="{main}" xmlns:r="{rel}"><sheets>{list}</sheets></workbook>"#),
    ));
    files.push((
        "xl/_rels/workbook.xml.rels".into(),
        format!(
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
        ),
    ));
    files.push((
        "xl/sharedStrings.xml".into(),
        format!(r#"<sst xmlns="{main}">{strings}</sst>"#),
    ));
    files.push((
        "_rels/.rels".into(),
        format!(
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{rel}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
        ),
    ));
    let entries: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_bytes()))
        .collect();
    zip_of(&entries)
}

/// A glyph of a test page: its Unicode text and its left edge, in the order
/// written to the file. Every glyph is 5 units wide.
pub type Placed = (&'static str, f64);

/// One page per entry; each page is a list of lines, each line its glyphs.
pub fn pdf(pages: &[Vec<Vec<Placed>>]) -> Vec<u8> {
    let mut texts: Vec<&str> = Vec::new();
    let contents: Vec<String> = pages
        .iter()
        .map(|lines| {
            let mut content = String::from("BT /F1 10 Tf\n");
            for (row, line) in lines.iter().enumerate() {
                let y = 700 - 20 * row;
                for (text, x) in line {
                    let code = texts.iter().position(|t| t == text).unwrap_or_else(|| {
                        texts.push(text);
                        texts.len() - 1
                    }) + 1;
                    content += &format!("1 0 0 1 {x} {y} Tm <{code:04X}> Tj\n");
                }
            }
            content + "ET"
        })
        .collect();

    let mut doc = Document::with_version("1.5");
    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CMapName /T def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    cmap += &format!("{} beginbfchar\n", texts.len());
    for (i, text) in texts.iter().enumerate() {
        let hex: String = text.encode_utf16().map(|u| format!("{u:04X}")).collect();
        cmap += &format!("<{:04X}> <{hex}>\n", i + 1);
    }
    cmap += "endbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend";
    let cmap = doc.add_object(Stream::new(dictionary! {}, cmap.into_bytes()));
    let descendant = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "CIDFontType2", "BaseFont" => "T",
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
        "FontDescriptor" => dictionary! { "Type" => "FontDescriptor", "FontName" => "T" },
        "DW" => 500,
    });
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type0", "BaseFont" => "T",
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![descendant.into()],
        "ToUnicode" => cmap,
    });
    let resources = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font } });
    let contents = contents
        .into_iter()
        .map(|c| (c.into_bytes(), resources))
        .collect();
    finish(doc, contents)
}

/// Wraps content streams into pages and a catalog, and saves.
fn finish(mut doc: Document, pages: Vec<(Vec<u8>, lopdf::ObjectId)>) -> Vec<u8> {
    let tree = doc.new_object_id();
    let count = pages.len() as i64;
    let kids: Vec<Object> = pages
        .into_iter()
        .map(|(content, resources)| {
            let content = doc.add_object(Stream::new(dictionary! {}, content));
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => tree, "Contents" => content,
                "Resources" => resources,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
            .into()
        })
        .collect();
    doc.objects.insert(
        tree,
        dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into(),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

/// A scanned page: one picture (arbitrary bytes standing for a JPEG), no text.
pub fn scanned_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let image = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Image", "Width" => 8, "Height" => 8,
            "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
        },
        (0..=255u8).collect(),
    ));
    let resources = doc.add_object(dictionary! { "XObject" => dictionary! { "Im0" => image } });
    finish(
        doc,
        vec![(b"q 500 0 0 700 40 60 cm /Im0 Do Q".to_vec(), resources)],
    )
}

/// A form that draws itself: followed blindly, it overflows the stack.
pub fn self_drawing_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let form = doc.new_object_id();
    let resources = doc.add_object(dictionary! { "XObject" => dictionary! { "X0" => form } });
    doc.objects.insert(
        form,
        Stream::new(
            dictionary! { "Type" => "XObject", "Subtype" => "Form" },
            b"/X0 Do".to_vec(),
        )
        .into(),
    );
    finish(doc, vec![(b"/X0 Do".to_vec(), resources)])
}

/// A page tree whose root is its own parent, with nothing to inherit.
pub fn looping_parent_pdf() -> Vec<u8> {
    let mut doc = Document::load_mem(&pdf(&[vec![vec![("a", 10.0)]]])).unwrap();
    let tree = doc
        .catalog()
        .unwrap()
        .get(b"Pages")
        .unwrap()
        .as_reference()
        .unwrap();
    doc.get_dictionary_mut(tree).unwrap().set("Parent", tree);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

/// A small PDF whose one stream unpacks to `size` zeros.
pub fn bomb_pdf(size: usize) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let resources = doc.add_object(dictionary! {});
    let mut stream = Stream::new(dictionary! {}, vec![b' '; size]);
    stream.compress().unwrap();
    doc.add_object(stream);
    finish(doc, vec![(b"BT ET".to_vec(), resources)])
}

pub fn locked_pdf() -> Vec<u8> {
    encrypted_pdf("user")
}

/// Encrypted, with an empty password to open it.
pub fn unlocked_but_encrypted_pdf() -> Vec<u8> {
    encrypted_pdf("")
}

fn encrypted_pdf(user_password: &str) -> Vec<u8> {
    use lopdf::{EncryptionState, EncryptionVersion, Permissions};
    let mut doc = Document::load_mem(&pdf(&[vec![vec![("a", 10.0)]]])).unwrap();
    let id = Object::string_literal("0123456789abcdef");
    doc.trailer.set("ID", vec![id.clone(), id]);
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: "owner",
        user_password,
        key_length: 128,
        permissions: Permissions::all(),
    })
    .unwrap();
    doc.encrypt(&state).unwrap();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}
