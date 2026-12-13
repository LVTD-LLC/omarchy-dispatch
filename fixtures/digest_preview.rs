/// Return up to 'limit' newest headlines, newest first.
/// The input is already sorted newest first. An empty inbox must return an empty slice.
pub fn digest_preview(headlines: &[String], limit: usize) -> &[String] {
    let count = limit.min(headlines.len());
    &headlines[..count]
}

/// Percentage of deliveries opened, rounded down. Zero deliveries must return zero.
pub fn open_rate(opened: u32, delivered: u32) -> u32 {
    if delivered == 0 {
        return 0;
    }
    (opened / delivered) * 100
}
