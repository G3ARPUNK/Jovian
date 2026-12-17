//! ⌘F search in the editor: finding every occurrence of the query in the text.

use std::ops::Range;

/// Byte ranges of every occurrence of `query` in `text`, case-insensitive,
/// without overlaps, in order. An empty query finds nothing.
pub fn matches(text: &str, query: &str) -> Vec<Range<usize>> {
    let query: Vec<char> = query.chars().collect();
    let mut found = Vec::new();
    if query.is_empty() {
        return found;
    }
    let mut start = 0;
    while start < text.len() {
        match match_at(&text[start..], &query) {
            Some(len) => {
                found.push(start..start + len);
                start += len;
            }
            None => start += text[start..].chars().next().map_or(1, char::len_utf8),
        }
    }
    found
}

/// The matches of the last search, recomputed only when the text or the query
/// changes: while the ⌘F bar is open they are needed several times per frame
/// (count, highlighting, scrolling), and a search walks the whole text.
#[derive(Default)]
pub struct Cache {
    text: String,
    query: String,
    ranges: Vec<Range<usize>>,
}

impl Cache {
    /// `matches(text, query)`, from the cache if nothing changed.
    pub fn get(&mut self, text: &str, query: &str) -> &[Range<usize>] {
        if self.text != text || self.query != query {
            self.ranges = matches(text, query);
            text.clone_into(&mut self.text);
            query.clone_into(&mut self.query);
        }
        &self.ranges
    }
}

/// Length in bytes of `query` if `text` starts with it (case-insensitive).
fn match_at(text: &str, query: &[char]) -> Option<usize> {
    let mut chars = text.char_indices();
    for q in query {
        let (_, c) = chars.next()?;
        if !c.to_lowercase().eq(q.to_lowercase()) {
            return None;
        }
    }
    Some(chars.next().map_or(text.len(), |(i, _)| i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_occurrence() {
        let text = "Café, CAFÉ et café crème";
        let found = matches(text, "café");
        let words: Vec<&str> = found.iter().map(|r| &text[r.clone()]).collect();
        assert_eq!(words, ["Café", "CAFÉ", "café"]);
        // Without overlaps: "aa" twice in "aaaa", not three times.
        assert_eq!(matches("aaaa", "aa"), [0..2, 2..4]);
        assert!(matches("texte", "").is_empty());
        assert!(matches("texte", "absent").is_empty());
        // At the very end of the text.
        assert_eq!(matches("fin é", "é").first(), Some(&(4..6)));
    }

    #[test]
    fn cache_follows_text_and_query() {
        let mut cache = Cache::default();
        assert_eq!(cache.get("a b a", "a"), [0..1, 4..5]);
        assert_eq!(cache.get("a b a", "b").first(), Some(&(2..3)));
        assert_eq!(cache.get("b b", "b"), [0..1, 2..3]);
        assert!(cache.get("b b", "").is_empty());
    }
}
