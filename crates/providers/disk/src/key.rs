use rand::Rng;

/// Reads or creates this disk's URL-signing secret (0600).
pub fn signing_secret(dir: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    let path = dir.join("signing.key");
    if let Ok(s) = std::fs::read_to_string(&path) {
        let bytes: Option<Vec<u8>> = (0..s.trim().len())
            .step_by(2)
            .map(|i| u8::from_str_radix(s.trim().get(i..i + 2)?, 16).ok())
            .collect();
        if let Some(b) = bytes.filter(|b| b.len() >= 32) {
            return Ok(b);
        }
        anyhow::bail!("storage signing.key is corrupt");
    }
    std::fs::create_dir_all(dir)?;
    let mut raw = [0u8; 32];
    rand::rng().fill_bytes(&mut raw);
    let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    std::io::Write::write_all(&mut opts.open(&path)?, hex.as_bytes())?;
    Ok(raw.to_vec())
}
