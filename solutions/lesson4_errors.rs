//! # Lesson 4: `throws` → `Result<T, E>`
//!
//! Swift already has `Result`, but mostly uses `throws`. Rust only has `Result`.
//!
//! | Swift                              | Rust                                         |
//! |------------------------------------|----------------------------------------------|
//! | `enum MyError: Error { ... }`      | `enum MyError { ... }` + `impl Error`        |
//! | `func f() throws -> Int`           | `fn f() -> Result<i32, MyError>`             |
//! | `throw MyError.bad`                | `return Err(MyError::Bad);`                  |
//! | `return 5`                         | `Ok(5)`                                      |
//! | `try f()` (propagate)              | `f()?`                                       |
//! | `do { try f() } catch { ... }`     | `match f() { Ok(v) => ..., Err(e) => ... }`  |
//! | `try? f()`                         | `f().ok()`                                   |
//!
//! Run: `cargo test lesson4`
#![allow(unused_variables)]

use std::fmt;

// ───────────────────────── Worked example ─────────────────────────

/// Swift: `enum LoginError: Error { case emptyUsername; case passwordTooShort(min: Int) }`
#[derive(Debug, PartialEq)]
pub enum LoginError {
    EmptyUsername,
    PasswordTooShort { min: usize },
}

/// Like Swift's `LocalizedError.errorDescription`: how the error prints.
impl fmt::Display for LoginError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoginError::EmptyUsername => write!(f, "username is empty"),
            LoginError::PasswordTooShort { min } => write!(f, "password needs {min}+ characters"),
        }
    }
}

impl std::error::Error for LoginError {}

/// Swift: `func validateLogin(username: String, password: String) throws`
pub fn validate_login(username: &str, password: &str) -> Result<(), LoginError> {
    if username.trim().is_empty() {
        return Err(LoginError::EmptyUsername);
    }
    if password.len() < 8 {
        return Err(LoginError::PasswordTooShort { min: 8 });
    }
    Ok(()) // `()` is Rust's `Void`
}

/// Swift: `do { try validateLogin(...); return "Welcome!" } catch { return "Login failed: \(error)" }`
pub fn login_message(username: &str, password: &str) -> String {
    match validate_login(username, password) {
        Ok(()) => "Welcome!".to_string(),
        Err(e) => format!("Login failed: {e}"),
    }
}

// ─────────────────────────── Exercises ───────────────────────────

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingField(&'static str),
    InvalidAge(String),
    TooYoung(u8),
}

#[derive(Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub age: u8,
}

/// **Exercise 4.1**: parse an age like `" 30 "`.
/// - Not a number (or doesn't fit in a `u8`) → `Err(InvalidAge(<the trimmed text>))`
/// - Under 13 → `Err(TooYoung(age))`
/// - Otherwise → `Ok(age)`
///
/// Swift: `guard let age = UInt8(trimmed) else { throw ParseError.invalidAge(trimmed) }`
/// Hint: `.parse::<u8>()` returns a `Result` with the wrong error type.
/// `.map_err(|_| ParseError::InvalidAge(...))?` converts it, then propagates it.
pub fn parse_age(text: &str) -> Result<u8, ParseError> {
    let trimmed = text.trim();
    let age = trimmed
        .parse::<u8>()
        .map_err(|_| ParseError::InvalidAge(trimmed.to_string()))?;
    if age < 13 {
        return Err(ParseError::TooYoung(age));
    }
    Ok(age)
}

/// **Exercise 4.2**: parse a CSV line like `"Alice, 30"` into a `Member`.
/// - Empty name → `Err(MissingField("name"))`
/// - No comma → `Err(MissingField("age"))`
/// - Bad age → whatever `parse_age` returns (propagate it with `?`)
///
/// Hint: `line.split_once(',')` returns `Option<(&str, &str)>`.
/// `.ok_or(ParseError::MissingField("age"))?` turns a `None` into an error and propagates it.
pub fn parse_member(line: &str) -> Result<Member, ParseError> {
    let (name, age_text) = line.split_once(',').ok_or(ParseError::MissingField("age"))?;
    let name = name.trim();
    if name.is_empty() {
        return Err(ParseError::MissingField("name"));
    }
    let age = parse_age(age_text)?;
    Ok(Member { name: name.to_string(), age })
}

/// **Exercise 4.3**: parse every line; stop at the first error.
///
/// Swift: `try lines.map { try parseMember($0) }`
/// Hint: a Rust superpower. `.collect()` can build a `Result<Vec<_>, _>` directly from an
/// iterator of `Result`s, and it stops at the first `Err`.
pub fn parse_all(lines: &[&str]) -> Result<Vec<Member>, ParseError> {
    lines.iter().map(|line| parse_member(line)).collect()
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_login() {
        assert_eq!(login_message("sam", "correct-horse"), "Welcome!");
        assert_eq!(login_message(" ", "correct-horse"), "Login failed: username is empty");
        assert_eq!(login_message("sam", "short"), "Login failed: password needs 8+ characters");
    }

    #[test]
    fn ex4_1_parse_age() {
        assert_eq!(parse_age("30"), Ok(30));
        assert_eq!(parse_age("  42 "), Ok(42));
        assert_eq!(parse_age("abc"), Err(ParseError::InvalidAge("abc".into())));
        assert_eq!(parse_age("300"), Err(ParseError::InvalidAge("300".into())));
        assert_eq!(parse_age("9"), Err(ParseError::TooYoung(9)));
    }

    #[test]
    fn ex4_2_parse_member() {
        assert_eq!(parse_member("Alice, 30"), Ok(Member { name: "Alice".into(), age: 30 }));
        assert_eq!(parse_member(" , 30"), Err(ParseError::MissingField("name")));
        assert_eq!(parse_member("Alice"), Err(ParseError::MissingField("age")));
        assert_eq!(parse_member("Bob, 7"), Err(ParseError::TooYoung(7)));
        assert_eq!(parse_member("Bob, x"), Err(ParseError::InvalidAge("x".into())));
    }

    #[test]
    fn ex4_3_parse_all() {
        assert_eq!(
            parse_all(&["Alice, 30", "Bob, 41"]),
            Ok(vec![
                Member { name: "Alice".into(), age: 30 },
                Member { name: "Bob".into(), age: 41 },
            ])
        );
        assert_eq!(parse_all(&["Alice, 30", "Kid, 5", "Nope"]), Err(ParseError::TooYoung(5)));
        assert_eq!(parse_all(&[]), Ok(vec![]));
    }
}
