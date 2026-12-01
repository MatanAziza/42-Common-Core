pub fn clear() -> Result<String, String> {
    Ok("\u{1b}[2J\u{1b}[H".to_string())
}
