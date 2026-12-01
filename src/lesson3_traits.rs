//! # Lesson 3: Protocols → traits
//!
//! | Swift                                   | Rust                                     |
//! |-----------------------------------------|------------------------------------------|
//! | `protocol MediaItem { ... }`            | `trait MediaItem { ... }`                |
//! | `extension MediaItem { default impl }`  | a default method body inside the trait   |
//! | `struct Video: MediaItem`               | `impl MediaItem for Video { ... }`       |
//! | `func f<T: MediaItem>(_ x: T)`          | `fn f<T: MediaItem>(x: &T)`              |
//! | `[any MediaItem]`                       | `Vec<Box<dyn MediaItem>>`                |
//! | `Equatable`, `Hashable`, `Codable`      | `#[derive(PartialEq, Hash)]`, `serde`    |
//!
//! Run: `cargo test lesson3`
#![allow(unused_variables)]

/// Swift:
/// ```swift
/// protocol MediaItem {
///     var title: String { get }
///     var minutes: Int { get }
/// }
/// extension MediaItem {
///     var summary: String { "\(title) (\(minutes) min)" }
/// }
/// ```
pub trait MediaItem {
    fn title(&self) -> String;
    fn minutes(&self) -> u32;

    /// A default implementation, like a Swift protocol extension.
    /// Types can override it.
    fn summary(&self) -> String {
        format!("{} ({} min)", self.title(), self.minutes())
    }
}

// ───────────────────────── Worked example ─────────────────────────

pub struct Video {
    pub title: String,
    pub seconds: u32,
}

/// Swift: `extension Video: MediaItem { ... }`
impl MediaItem for Video {
    fn title(&self) -> String {
        self.title.clone()
    }

    fn minutes(&self) -> u32 {
        self.seconds.div_ceil(60) // round up: 61 seconds → 2 min
    }
    // `summary` uses the default.
}

// ─────────────────────────── Exercises ───────────────────────────

pub struct Article {
    pub title: String,
    pub author: String,
    pub word_count: u32,
}

pub struct Podcast {
    pub title: String,
    pub host: String,
    pub minutes: u32,
}

/// **Exercise 3.1**: make `Article` a `MediaItem`.
/// - `minutes`: reading time at 200 words per minute, rounded up, and at least 1.
/// - Override `summary` to return `"<title> by <author> (<n> min read)"`.
///
/// Hint: look at how `Video` does it. `.max(1)` gives "at least 1".
impl MediaItem for Article {
    fn title(&self) -> String {
        todo!("Exercise 3.1")
    }

    fn minutes(&self) -> u32 {
        todo!("Exercise 3.1")
    }

    fn summary(&self) -> String {
        todo!("Exercise 3.1")
    }
}

/// **Exercise 3.2**: make `Podcast` a `MediaItem`. Keep the default `summary`.
impl MediaItem for Podcast {
    fn title(&self) -> String {
        todo!("Exercise 3.2")
    }

    fn minutes(&self) -> u32 {
        todo!("Exercise 3.2")
    }
}

/// **Exercise 3.3**: total minutes across a mixed list of media.
///
/// Swift: `func totalMinutes(_ items: [any MediaItem]) -> Int`
/// `dyn MediaItem` is Rust's `any MediaItem` (dynamic dispatch). It must live behind
/// a pointer like `Box`, because different types have different sizes.
pub fn total_minutes(items: &[Box<dyn MediaItem>]) -> u32 {
    todo!("Exercise 3.3")
}

/// **Exercise 3.4**: the longest item in a list of one type, or `None` if the list is empty.
///
/// Swift: `func longest<T: MediaItem>(_ items: [T]) -> T?`
/// Generics with a trait bound use static dispatch, like Swift generics.
/// Hint: iterators have `.max_by_key(|item| ...)`.
pub fn longest<T: MediaItem>(items: &[T]) -> Option<&T> {
    todo!("Exercise 3.4")
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn article(words: u32) -> Article {
        Article {
            title: "Ownership 101".into(),
            author: "Ferris".into(),
            word_count: words,
        }
    }

    fn podcast(title: &str, minutes: u32) -> Podcast {
        Podcast {
            title: title.into(),
            host: "Host".into(),
            minutes,
        }
    }

    #[test]
    fn example_video() {
        let v = Video {
            title: "WWDC Recap".into(),
            seconds: 61,
        };
        assert_eq!(v.minutes(), 2);
        assert_eq!(v.summary(), "WWDC Recap (2 min)");
    }

    #[test]
    fn ex3_1_article() {
        assert_eq!(article(1000).minutes(), 5);
        assert_eq!(article(1001).minutes(), 6);
        assert_eq!(article(0).minutes(), 1);
        assert_eq!(article(1000).title(), "Ownership 101");
        assert_eq!(
            article(1000).summary(),
            "Ownership 101 by Ferris (5 min read)"
        );
    }

    #[test]
    fn ex3_2_podcast() {
        let p = podcast("Rustacean Station", 45);
        assert_eq!(p.title(), "Rustacean Station");
        assert_eq!(p.minutes(), 45);
        assert_eq!(p.summary(), "Rustacean Station (45 min)");
    }

    #[test]
    fn ex3_3_total_minutes() {
        let items: Vec<Box<dyn MediaItem>> = vec![
            Box::new(Video {
                title: "V".into(),
                seconds: 120,
            }),
            Box::new(article(400)),
            Box::new(podcast("P", 30)),
        ];
        assert_eq!(total_minutes(&items), 2 + 2 + 30);
        assert_eq!(total_minutes(&[]), 0);
    }

    #[test]
    fn ex3_4_longest() {
        let pods = vec![
            podcast("Short", 10),
            podcast("Long", 90),
            podcast("Mid", 40),
        ];
        assert_eq!(longest(&pods).map(|p| p.title()), Some("Long".to_string()));
        let none: Vec<Podcast> = vec![];
        assert!(longest(&none).is_none());
    }
}
