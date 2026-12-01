# Swift → Rust

Learn Rust by mapping it onto what you already know from Swift.
Five lessons, 20 exercises, each checked by tests.

![Swift vs Rust benchmarks: Rust was faster in 4 of 4 benchmarks, up to 1.6× faster with half the peak memory on binary trees](assets/swift-vs-rust.png)

## How it works

```bash
cargo run              # see the worked examples
cargo test lesson1     # check your Lesson 1 exercises
cargo test             # check everything
```

1. Open a lesson in `src/`. Read the table at the top and the worked example.
2. Replace each `todo!("Exercise X.Y")` with your code.
3. Run `cargo test lessonN` until it's green. Read the compiler errors; they're good.
4. Stuck for more than 15 minutes? Peek at `solutions/`, then close it and write it yourself.

If `cargo` isn't found in a terminal, run `. "$HOME/.cargo/env"`.

## Progress

| Lesson | Topic | Swift idea it maps to | Done |
|---|---|---|---|
| 1 | `src/lesson1_structs_enums.rs` | `struct`, `enum`, `switch` | ✅ |
| 2 | `src/lesson2_optionals.rs` | `?`, `if let`, `guard let`, `??` | ✅ |
| 3 | `src/lesson3_traits.rs` | `protocol`, extensions, generics, `any` | ☐ |
| 4 | `src/lesson4_errors.rs` | `throws`, `try`, `do/catch` | ☐ |
| 5 | `src/lesson5_ownership.rs` | ARC, `inout` → ownership and borrowing | ☐ |

Lesson 5 is the new idea. Lessons 1–4 should feel familiar.

## Compiler challenges (after Lesson 5)

Paste each one into `main()` in `src/main.rs`, run `cargo run`, read the error, and fix it.

```rust
// 1. Why can't you use `title` after this? Give two different fixes.
let title = String::from("Yellow");
let moved = title;
println!("{title}");
```

```rust
// 2. Why won't this compile? (Hint: rule 3 in Lesson 5.)
let mut tracks = vec![String::from("A")];
let first = &tracks[0];
tracks.push(String::from("B"));
println!("{first}");
```

## Editor setup

Use VS Code or Cursor with the **rust-analyzer** extension. It gives you inline types,
autocomplete and errors as you type, much like Xcode.

## After this

- Read chapters 1–10 of [the Book](https://doc.rust-lang.org/book/) alongside these lessons.
- Do [Rustlings](https://github.com/rust-lang/rustlings) (`cargo install rustlings`) for extra practice.
- Next project: a CLI tool using `clap` and `serde`, then a backend with `axum` and `sqlx`.
