//! # Lesson 5: ARC → ownership and borrowing
//!
//! This is the one genuinely new idea. In Swift, ARC counts references at runtime and
//! frees memory when the count hits zero. Rust does the bookkeeping at *compile time*:
//!
//! 1. Every value has exactly one **owner**. When the owner goes out of scope, it's freed.
//! 2. Assigning or passing a `String`/`Vec` **moves** it. The old variable can't be used.
//!    (Swift copies value types; Rust moves them unless you call `.clone()`.)
//! 3. You can **borrow** instead of moving:
//!    - `&T`: read-only borrow. Any number at once.
//!    - `&mut T`: read-write borrow, like Swift `inout`. Only one at a time, and no
//!      `&T` borrows while it exists. That rule is how Rust prevents data races.
//!
//! When the compiler complains, it's almost always about rules 2 or 3. Read the error
//! message carefully; it usually tells you the fix.
//!
//! Run: `cargo test lesson5`
#![allow(unused_variables, unused_mut)]

use crate::lesson1_structs_enums::Track;
use std::collections::HashMap;

// ───────────────────────── Worked example ─────────────────────────

/// `&str` borrows: the caller keeps ownership, nothing is copied.
pub fn shout(text: &str) -> String {
    text.to_uppercase()
}

/// `&mut` is Swift's `inout`. Call it as `double_all(&mut numbers)`, like `doubleAll(&numbers)`.
pub fn double_all(values: &mut Vec<i32>) {
    for v in values.iter_mut() {
        *v *= 2; // `*` dereferences: "the value this reference points to"
    }
}

/// Taking `String` (not `&str`) means the caller hands over ownership.
/// We can change it freely and give it back, with no copy.
pub fn into_shouted(mut text: String) -> String {
    text.make_ascii_uppercase();
    text
}

// ─────────────────────────── Exercises ───────────────────────────

/// **Exercise 5.1**: add a tag to the list, in place.
/// - Trim whitespace and lowercase it first.
/// - Ignore empty tags.
/// - Don't add duplicates.
///
/// Swift: `func addTag(_ tags: inout [String], _ tag: String)`
/// Hint: `.trim()`, `.to_lowercase()`, `tags.contains(&tag)`, `tags.push(tag)`.
pub fn add_tag(tags: &mut Vec<String>, tag: &str) {
    let tag = tag.trim().to_lowercase();
    if !tag.is_empty() && !tags.contains(&tag) {
        tags.push(tag);
    }
}

/// **Exercise 5.2**: count how often each word appears, ignoring case.
/// `"The cat the hat"` → `{"the": 2, "cat": 1, "hat": 1}`
///
/// Swift: `var counts: [String: Int] = [:]; counts[word, default: 0] += 1`
/// Hint: `text.split_whitespace()`, and `*counts.entry(key).or_insert(0) += 1`
/// is Rust's version of `counts[key, default: 0] += 1`.
pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// **Exercise 5.3**: return whichever string has more characters (`a` if tied).
///
/// The `'a` is a *lifetime*: it tells the compiler "the returned reference lives as long
/// as both inputs do". Swift never needs this because ARC keeps things alive for you.
/// Hint: `.chars().count()` counts characters (`.len()` counts bytes, like `utf8.count`).
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.chars().count() > a.chars().count() { b } else { a }
}

/// **Exercise 5.4**: turn a playlist into its titles, **without cloning anything**.
///
/// We own `tracks` (it was moved in), so we can move each `title` out of it.
/// Hint: `.into_iter()` consumes the Vec and yields owned `Track`s (`.iter()` only borrows).
pub fn into_titles(tracks: Vec<Track>) -> Vec<String> {
    tracks.into_iter().map(|t| t.title).collect()
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_borrowing() {
        let name = String::from("ferris");
        assert_eq!(shout(&name), "FERRIS");
        assert_eq!(name, "ferris"); // still usable: we only lent it

        let mut nums = vec![1, 2, 3];
        double_all(&mut nums);
        assert_eq!(nums, vec![2, 4, 6]);

        let loud = into_shouted(name); // `name` is moved here...
        assert_eq!(loud, "FERRIS"); // ...and can't be used after this line
    }

    #[test]
    fn ex5_1_add_tag() {
        let mut tags = vec!["swift".to_string()];
        add_tag(&mut tags, "  Rust ");
        add_tag(&mut tags, "rust");
        add_tag(&mut tags, "SWIFT");
        add_tag(&mut tags, "   ");
        assert_eq!(tags, vec!["swift", "rust"]);
    }

    #[test]
    fn ex5_2_word_counts() {
        let counts = word_counts("The cat  the HAT\nthe end");
        assert_eq!(counts.get("the"), Some(&3));
        assert_eq!(counts.get("cat"), Some(&1));
        assert_eq!(counts.get("hat"), Some(&1));
        assert_eq!(counts.len(), 4);
        assert!(word_counts("").is_empty());
    }

    #[test]
    fn ex5_3_longer() {
        assert_eq!(longer("swift", "rustacean"), "rustacean");
        assert_eq!(longer("café", "cafe"), "café"); // tie on characters → first
        assert_eq!(longer("abc", "ab"), "abc");
    }

    #[test]
    fn ex5_4_into_titles() {
        let tracks = vec![Track::new("One", "A", 1), Track::new("Two", "B", 2)];
        assert_eq!(into_titles(tracks), vec!["One", "Two"]);
    }
}
