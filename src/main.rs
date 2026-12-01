//! `cargo run` shows the worked examples from each lesson.
//! This file is also your playground: try things here and run them.

use swift_to_rust::lesson1_structs_enums::{Priority, Track};
use swift_to_rust::lesson2_optionals::{User, email_greeting, greeting};
use swift_to_rust::lesson3_traits::{MediaItem, Video};
use swift_to_rust::lesson4_errors::login_message;
use swift_to_rust::lesson5_ownership::{double_all, shout};

fn main() {
    println!("Swift → Rust: worked examples\n");

    // Lesson 1: structs and enums
    let track = Track::new("Clair de Lune", "Debussy", 303);
    println!(
        "1. {} by {} ({})",
        track.title,
        track.artist,
        track.formatted_duration()
    );
    println!("   Priority::High is {}", Priority::High.emoji());

    // Lesson 2: optionals
    let mut user = User::new("Sam");
    println!("2. {}", greeting(&user));
    user.nickname = Some("Sammy".to_string());
    println!("   {}", greeting(&user));
    println!("   {}", email_greeting(&user));

    // Lesson 3: traits
    let video = Video {
        title: "WWDC Recap".to_string(),
        seconds: 754,
    };
    println!("3. {}", video.summary());

    // Lesson 4: errors
    println!("4. {}", login_message("sam", "short"));
    println!("   {}", login_message("sam", "correct-horse"));

    // Lesson 5: ownership
    let mut numbers = vec![1, 2, 3];
    double_all(&mut numbers);
    println!("5. {} {:?}", shout("borrowed, not moved"), numbers);

    println!("\nNext: run `cargo test lesson1` and make the failing tests pass.");
}
