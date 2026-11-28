//! Word statistics for plain text.

use std::collections::HashMap;

/// Summary statistics for a piece of text.
#[derive(Debug, PartialEq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

/// Splits text into lowercase words, stripping surrounding punctuation.
pub fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Counts lines, words and characters (Unicode scalar values).
pub fn stats(text: &str) -> Stats {
    Stats {
        lines: text.lines().count(),
        words: words(text).len(),
        chars: text.chars().count(),
    }
}

/// Returns the `n` most frequent words, most frequent first.
/// Ties are broken alphabetically so output is deterministic.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for w in words(text) {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(n);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_normalizes_words() {
        assert_eq!(words("Hello, world! hello."), vec!["hello", "world", "hello"]);
    }

    #[test]
    fn counts_stats() {
        let s = stats("one two\nthree\n");
        assert_eq!(s, Stats { lines: 2, words: 3, chars: 14 });
    }

    #[test]
    fn counts_unicode_chars_not_bytes() {
        assert_eq!(stats("héllo").chars, 5);
    }

    #[test]
    fn top_words_orders_by_count_then_alpha() {
        let top = top_words("b a b c a b", 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }

    #[test]
    fn top_words_handles_n_larger_than_vocab() {
        assert_eq!(top_words("a", 10).len(), 1);
    }

    #[test]
    fn empty_input() {
        assert_eq!(stats(""), Stats { lines: 0, words: 0, chars: 0 });
        assert!(top_words("", 3).is_empty());
    }
}
