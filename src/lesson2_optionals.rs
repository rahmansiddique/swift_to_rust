//! # Lesson 2: Optionals → `Option<T>`
//!
//! Swift `String?` is literally `Optional<String>`. Rust spells it `Option<String>`,
//! with cases `Some(value)` and `None` (Swift's `.some(value)` and `nil`).
//!
//! | Swift                         | Rust                                          |
//! |-------------------------------|-----------------------------------------------|
//! | `if let x = opt { }`          | `if let Some(x) = opt { }`                    |
//! | `guard let x = opt else { }`  | `let Some(x) = opt else { return ... };`      |
//! | `opt ?? fallback`             | `opt.unwrap_or(fallback)`                     |
//! | `opt.map { ... }`             | `opt.map(\|x\| ...)`                          |
//! | `a?.b?.c` (optional chaining) | `?` inside a function that returns `Option`   |
//! | `opt!` (force unwrap)         | `opt.unwrap()` (avoid it, same as in Swift)   |
//!
//! Run: `cargo test lesson2`
#![allow(unused_variables)]

/// Swift:
/// ```swift
/// struct User {
///     var name: String
///     var nickname: String?
///     var email: String?
///     var manager: User?   // (Swift would need `indirect` or a class here)
/// }
/// ```
/// `Box<User>` puts the manager on the heap, so the struct isn't infinitely large.
#[derive(Debug, Clone, Default)]
pub struct User {
    pub name: String,
    pub nickname: Option<String>,
    pub email: Option<String>,
    pub manager: Option<Box<User>>,
}

impl User {
    /// `..Default::default()` fills the remaining fields with `None`.
    pub fn new(name: &str) -> Self {
        User {
            name: name.to_string(),
            ..Default::default()
        }
    }
}

// ───────────────────────── Worked example ─────────────────────────

/// Swift: `if let nickname = user.nickname { ... } else { ... }`
pub fn greeting(user: &User) -> String {
    // `&user.nickname` borrows the Option instead of moving the String out of `user`.
    if let Some(nickname) = &user.nickname {
        format!("Hey {nickname}!")
    } else {
        format!("Hello, {}.", user.name)
    }
}

/// Swift: `guard let email = user.email else { return "No email on file" }`
pub fn email_greeting(user: &User) -> String {
    let Some(email) = &user.email else {
        return "No email on file".to_string();
    };
    format!("We'll write to {email}")
}

// ─────────────────────────── Exercises ───────────────────────────

/// **Exercise 2.1**: the nickname if there is one, otherwise the name.
///
/// Swift: `user.nickname ?? user.name`
/// Hint: `.clone()` the Option, then `.unwrap_or(...)` or `.unwrap_or_else(|| ...)`.
pub fn display_name(user: &User) -> String {
    let display_name = user.nickname.clone();
    display_name.unwrap_or_else(|| user.name.to_string())
}

/// **Exercise 2.2**: the part of the email after `@`, e.g. `"sam@example.com"` → `"example.com"`.
/// Return `None` if there's no email or it has no `@`.
///
/// Swift: `user.email?.split(separator: "@").last`
/// Hint: in a function returning `Option`, `x?` means "unwrap, or return None now".
/// `user.email.as_ref()?` gives you a `&String`; `.split_once('@')` returns `Option<(&str, &str)>`.
pub fn email_domain(user: &User) -> Option<String> {
    let user_email = user.email.as_ref()?;
    let (_, domain) = user_email.split_once('@')?;
    Some(domain.to_string())
}

/// **Exercise 2.3**: the manager's name, if there is a manager.
///
/// Swift: `user.manager?.name`
/// Hint: `.as_ref()` turns `&Option<Box<User>>` into `Option<&Box<User>>`, then `.map(...)`.
pub fn manager_name(user: &User) -> Option<String> {
    let manager = user.manager.as_ref();
    manager.map(|f| f.name.clone())
}

/// **Exercise 2.4**: the manager's manager's name.
///
/// Swift: `user.manager?.manager?.name`
/// Hint: chain `?` twice, the same way you did in 2.2.
pub fn skip_level_manager_name(user: &User) -> Option<String> {
    let managers_manager = user.manager.as_ref()?.manager.as_ref();
    managers_manager.map(|f| f.name.clone())
}

/// **Exercise 2.5**: parse a port number from text like `" 8080 "`.
/// Return `None` if it isn't a valid number from 1 to 65535.
///
/// Swift: `UInt16(text.trimmingCharacters(in: .whitespaces))`, then reject 0
/// Hint: `.trim()`, `.parse::<u16>()` returns a `Result`; `.ok()` converts it to an `Option`.
/// `.filter(|p| ...)` keeps the value only if the condition holds.
pub fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse::<u16>().ok().filter(|&p| p != 0)
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn org() -> User {
        let mut ceo = User::new("Ada");
        ceo.email = Some("ada@corp.io".into());
        let mut vp = User::new("Grace");
        vp.manager = Some(Box::new(ceo));
        let mut dev = User::new("Sam");
        dev.nickname = Some("Sammy".into());
        dev.manager = Some(Box::new(vp));
        dev
    }

    #[test]
    fn example_greetings() {
        assert_eq!(greeting(&org()), "Hey Sammy!");
        assert_eq!(greeting(&User::new("Lee")), "Hello, Lee.");
        assert_eq!(email_greeting(&User::new("Lee")), "No email on file");
    }

    #[test]
    fn ex2_1_display_name() {
        assert_eq!(display_name(&org()), "Sammy");
        assert_eq!(display_name(&User::new("Lee")), "Lee");
    }

    #[test]
    fn ex2_2_email_domain() {
        let mut u = User::new("Lee");
        assert_eq!(email_domain(&u), None);
        u.email = Some("lee@example.com".into());
        assert_eq!(email_domain(&u), Some("example.com".to_string()));
        u.email = Some("not-an-email".into());
        assert_eq!(email_domain(&u), None);
    }

    #[test]
    fn ex2_3_manager_name() {
        assert_eq!(manager_name(&org()), Some("Grace".to_string()));
        assert_eq!(manager_name(&User::new("Lee")), None);
    }

    #[test]
    fn ex2_4_skip_level_manager_name() {
        assert_eq!(skip_level_manager_name(&org()), Some("Ada".to_string()));
        let grace = org().manager.unwrap();
        assert_eq!(skip_level_manager_name(&grace), None);
    }

    #[test]
    fn ex2_5_parse_port() {
        assert_eq!(parse_port("8080"), Some(8080));
        assert_eq!(parse_port("  443 "), Some(443));
        assert_eq!(parse_port("0"), None);
        assert_eq!(parse_port("70000"), None);
        assert_eq!(parse_port("http"), None);
    }
}
