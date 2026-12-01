//! # Lesson 1: Structs and enums
//!
//! Good news: these work almost exactly like Swift.
//! - Swift `struct` → Rust `struct` (Rust has no classes at all)
//! - Swift `switch` → Rust `match` (exhaustive, just like Swift)
//! - Methods go in a separate `impl` block instead of inside the type
//! - `#[derive(...)]` auto-generates conformances, like Swift's `Equatable`
//!
//! Run: `cargo test lesson1`
#![allow(unused_variables)]

// ───────────────────────── Worked example ─────────────────────────

/// Swift:
/// ```swift
/// struct Track: Equatable {
///     let title: String
///     let artist: String
///     var durationSeconds: Int
/// }
/// ```
#[derive(Debug, Clone, PartialEq)] // Debug ≈ CustomDebugStringConvertible, PartialEq ≈ Equatable
pub struct Track {
    pub title: String,
    pub artist: String,
    pub duration_seconds: u32, // Rust uses snake_case, not camelCase
}

impl Track {
    /// Swift: `init(title:artist:durationSeconds:)`.
    /// Rust has no special initializer; `new` is just a naming convention.
    /// `&str` is a borrowed string slice (like a read-only view); `String` is an owned string.
    pub fn new(title: &str, artist: &str, duration_seconds: u32) -> Self {
        Track {
            title: title.to_string(),
            artist: artist.to_string(),
            duration_seconds,
        }
    }

    /// Swift: a computed property `var formattedDuration: String { ... }`.
    /// `&self` means "borrow self read-only", like a non-`mutating` method.
    pub fn formatted_duration(&self) -> String {
        format!(
            "{}:{:02}",
            self.duration_seconds / 60,
            self.duration_seconds % 60
        )
    }
}

/// Swift: `enum Priority { case low, medium, high }`
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    /// Swift `switch self { case .low: ... }` → Rust `match self { Priority::Low => ... }`
    pub fn emoji(self) -> &'static str {
        match self {
            Priority::Low => "🟢",
            Priority::Medium => "🟡",
            Priority::High => "🔴",
        }
    }
}

// ─────────────────────────── Exercises ───────────────────────────

/// Swift:
/// ```swift
/// enum LoadState {
///     case idle
///     case loading
///     case loaded([String])
///     case failed(message: String)
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum LoadState {
    Idle,
    Loading,
    Loaded(Vec<String>),        // Swift `[String]` → Rust `Vec<String>`
    Failed { message: String }, // named associated value
}

impl LoadState {
    /// **Exercise 1.1**: describe the state.
    /// - `Idle` → `"Idle"`
    /// - `Loading` → `"Loading…"`
    /// - `Loaded(items)` → `"Loaded 1 item"` or `"Loaded 3 items"` (singular for exactly 1)
    /// - `Failed { message }` → `"Error: <message>"`
    ///
    /// Hint: `match self { LoadState::Loaded(items) => ..., LoadState::Failed { message } => ..., ... }`
    /// and `format!("Error: {message}")` works like Swift's `"Error: \(message)"`.
    pub fn description(&self) -> String {
        match self {
            LoadState::Idle => "Idle".to_string(),
            LoadState::Loading => "Loading…".to_string(),
            LoadState::Loaded(items) => Self::loaded_state_string(items),
            LoadState::Failed { message } => format!("Error: {message}"),
        }
    }

    fn loaded_state_string(items: &Vec<String>) -> String {
        let word = if items.len() != 1 { "items" } else { "item" };
        format!("Loaded {} {}", items.len(), word)
    }

    /// **Exercise 1.2**: `true` for `Loaded` or `Failed`, `false` otherwise.
    ///
    /// Hint: in a `match`, `A | B => ...` matches either case, and `_` is Swift's `default`.
    pub fn is_finished(&self) -> bool {
        matches!(self, LoadState::Loaded(_) | LoadState::Failed { .. })
    }
}

/// **Exercise 1.3**: total length of a playlist, in seconds.
///
/// Swift: `tracks.reduce(0) { $0 + $1.durationSeconds }`
/// Hint: Rust iterators look a lot like Swift's: `.iter()`, `.map(...)`, `.sum()`.
/// Closures: Swift `{ $0.durationSeconds }` → Rust `|t| t.duration_seconds`.
pub fn playlist_duration(tracks: &[Track]) -> u32 {
    tracks.iter().map(|t| t.duration_seconds).sum()
}

/// **Exercise 1.4**: titles of every track by `artist`, in the original order.
///
/// Swift: `tracks.filter { $0.artist == artist }.map(\.title)`
/// Hint: `.filter(...)`, `.map(...)`, then `.collect()` to build the `Vec`.
/// You'll need `.clone()` on the title, because the Vec must own its Strings.
pub fn titles_by(tracks: &[Track], artist: &str) -> Vec<String> {
    tracks
        .iter()
        .filter_map(|t| {
            if t.artist == artist {
                Some(t.title.clone())
            } else {
                None
            }
        })
        .collect()
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Track> {
        vec![
            Track::new("Yellow", "Coldplay", 269),
            Track::new("Fix You", "Coldplay", 295),
            Track::new("Creep", "Radiohead", 238),
        ]
    }

    #[test]
    fn example_formatted_duration() {
        assert_eq!(Track::new("A", "B", 125).formatted_duration(), "2:05");
        assert_eq!(Priority::High.emoji(), "🔴");
    }

    #[test]
    fn ex1_1_description() {
        assert_eq!(LoadState::Idle.description(), "Idle");
        assert_eq!(LoadState::Loading.description(), "Loading…");
        assert_eq!(
            LoadState::Loaded(vec!["a".into()]).description(),
            "Loaded 1 item"
        );
        assert_eq!(
            LoadState::Loaded(vec!["a".into(), "b".into(), "c".into()]).description(),
            "Loaded 3 items"
        );
        assert_eq!(LoadState::Loaded(vec![]).description(), "Loaded 0 items");
        assert_eq!(
            LoadState::Failed {
                message: "Offline".into()
            }
            .description(),
            "Error: Offline"
        );
    }

    #[test]
    fn ex1_2_is_finished() {
        assert!(!LoadState::Idle.is_finished());
        assert!(!LoadState::Loading.is_finished());
        assert!(LoadState::Loaded(vec![]).is_finished());
        assert!(
            LoadState::Failed {
                message: "x".into()
            }
            .is_finished()
        );
    }

    #[test]
    fn ex1_3_playlist_duration() {
        assert_eq!(playlist_duration(&sample()), 802);
        assert_eq!(playlist_duration(&[]), 0);
    }

    #[test]
    fn ex1_4_titles_by() {
        assert_eq!(titles_by(&sample(), "Coldplay"), vec!["Yellow", "Fix You"]);
        assert_eq!(titles_by(&sample(), "Nobody"), Vec::<String>::new());
    }
}
