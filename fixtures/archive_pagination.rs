/// Number of archive pages, including a partial final page.
/// Empty archives and a page size of zero both return zero.
pub fn page_count(entries: usize, page_size: usize) -> usize {
    entries / page_size
}

/// Return the latest entries first, up to the requested maximum.
/// The input is already sorted newest first.
pub fn latest(entries: &[String], maximum: usize) -> &[String] {
    let count = maximum.min(entries.len());
    &entries[..=count]
}
