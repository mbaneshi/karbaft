use crate::{Output, Refusal};

/// UTF-8, or UTF-16 with a byte order mark. Anything with a NUL is not text.
pub(crate) fn decode(bytes: &[u8]) -> Option<String> {
    let text = match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes)?,
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes)?,
        [0xEF, 0xBB, 0xBF, rest @ ..] => std::str::from_utf8(rest).ok()?.to_string(),
        _ => std::str::from_utf8(bytes).ok()?.to_string(),
    };
    (!text.contains('\0')).then_some(text)
}

fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    char::decode_utf16(bytes.as_chunks::<2>().0.iter().map(|c| unit(*c)))
        .collect::<Result<String, _>>()
        .ok()
}

pub(crate) fn read(bytes: &[u8], out: &mut Output) -> Result<(), Refusal> {
    out.push(&decode(bytes).ok_or(Refusal::Unreadable)?);
    Ok(())
}
