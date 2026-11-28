# Contributing

Writing an exercise is the best way to make sure you understand a topic. Contributions are very welcome, especially from people who just finished the course.

## Repository layout

```text
quest/              the game, written in Rust (worth reading once you've done chapter 9)
  src/engine.rs     game state, plus the checker thread that re-runs cargo on save
  src/web.rs        a tiny std-only HTTP server for the browser UI
  assets/index.html the browser UI: one file, no build step, no CDN
exercises/          the broken programs players fix
  info.toml         the course map: chapters, exercises, XP, hints, in play order
  Cargo.toml        one [[bin]] per exercise
  01_basics/...     exercise files
solutions/          a reference solution for every exercise (same layout)
exercises-ext/      chapters that need external crates (tokio, serde), with solutions-ext/
warmups/            the programs behind the predict and arrange warm-ups
docs/               the C# → Rust cheat sheet
```

`exercises` and `solutions` are separate Cargo packages, not part of the root workspace, because the exercises don't compile on purpose.

## Adding an exercise

1. **Write the exercise** at `exercises/<chapter>/<name>.rs`, following the house style below.
2. **Write the reference solution** at `solutions/<chapter>/<name>.rs`: the same file, fixed, without the `// I AM NOT DONE` line, and with the **same tests**.
3. **Register it** as a `[[bin]]` in both `exercises/Cargo.toml` and `solutions/Cargo.toml`:

   ```toml
   [[bin]]
   name = "traits4"
   path = "06_traits/traits4.rs"
   ```

4. **Add it to `exercises/info.toml`** in play order, with a title, XP and a hint.
5. **Verify**:

   ```powershell
   cargo quest dev verify
   ```

   This checks that every exercise is registered, has the marker, fails as shipped, and that every solution passes. CI runs the same check on Windows and Linux.

## House style for exercises

- **Open with the C# you know.** Every exercise starts with a `🟦 C#` / `🦀 Rust` comparison and a short explanation of *why* Rust does it differently. Assume a professional .NET developer: skip the basics, explain the surprises.
- **One idea per exercise.** Bosses combine the ideas of their chapter.
- **The tests are the spec.** Players read the tests to find out what to build. Give them descriptive names.
- **Start broken.** Use a compile error that teaches something, or a `todo!()`. A compile error that teaches is better than a `todo!()`.
- **Hints nudge, they don't solve.** Point at the right API or concept. Show at most a line or two of code.
- **No external crates in exercises**, so a fresh clone works offline after the first build.
- Close with `// ✅ ...` and `// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.` followed by the marker.

XP guide: 10–20 for early chapters, 30–40 for later ones; bosses 40–100.

## Chapters that need crates

Most chapters only use the standard library, so the course builds fast and works offline. A chapter that needs external crates goes in the second pair of packages, `exercises-ext/` and `solutions-ext/`, which already depend on tokio and serde (add more there if needed). Mark the chapter in `info.toml`:

```toml
[[chapter]]
id = "18_json"
# ...
package = "ext"
```

Its exercises then live in `exercises-ext/<chapter>/` and are registered as `[[bin]]`s in `exercises-ext/Cargo.toml` and `solutions-ext/Cargo.toml`. `cargo quest dev verify` checks every package.

## Adding a warm-up

Warm-ups are bonus questions attached to an exercise in `exercises/info.toml`, shown in the browser game. Add one or more `[[exercise.warmup]]` tables right after the exercise they belong to:

```toml
[[exercise.warmup]]
kind = "predict"                         # what does this code do? (one shot)
prompt = "What does this print?"
snippet = "warmups/basics1_predict.rs"   # a complete program
options = ["Prints:\nLevel 20", "Prints:\nLevel 1", "It doesn't compile"]
answer = 0
explanation = "Why, in a sentence or three, with a C# comparison if it helps."

[[exercise.warmup]]
kind = "hypothesis"                      # before fixing the exercise: why does it fail?
prompt = "Why does Rust refuse this?"
options = ["...", "...", "..."]
answer = 0
expect_error = "E0502"                   # the shipped exercise must really fail with this
explanation = "..."

[[exercise.warmup]]
kind = "arrange"                         # put shuffled lines in a working order
prompt = "Put the lines in an order that prints: Score: 5"
snippet = "warmups/tutorial3_arrange.rs" # lines to shuffle between // arrange:start and // arrange:end
explanation = "..."
```

Predict options use exactly `Prints:\n<output>`, `It doesn't compile` or `It panics`. You don't need to run anything yourself: `cargo quest dev verify` compiles every snippet and fails if the marked answer isn't what Rust really does. It also checks that a hypothesis's error code really occurs, that an arrange puzzle's solution runs and prints the output quoted in the prompt, and that the shuffled starting order isn't already a solution. (If it is, make each line depend on the one before it.)

Write the snippets yourself: about the course's own scenarios, never copied from other courses or sites.

## Adding a chapter

Add a `[[chapter]]` entry to `info.toml` with an `id` (the folder name), a `title`, the `csharp` concepts it maps onto, and a `badge` name. Every chapter needs at least one boss: `cargo test -p quest` enforces that.

## Wanted: chapters and exercises

The course covers the language end to end now, so the best contributions are depth and polish:

- **More exercises and warm-ups** for any chapter. Three per chapter is a minimum, not a maximum.
- **Interop**: calling Rust from C# through a C ABI (`extern "C"`, `[DllImport]`/`LibraryImport`).
- **Web APIs** with axum, compared with ASP.NET Core minimal APIs (an `ext` chapter).
- **Unsafe Rust and FFI basics**, for the curious.
- **Translations** of the exercise comments.

## Working on the runner

```powershell
cargo test -p quest
cargo clippy -p quest
cargo fmt
```

Keep the runner dependency-light and cross-platform. Many players are on Windows and PowerShell, so don't add shell scripts.

The browser UI lives in `quest/assets/index.html` and is compiled into the binary with `include_str!`, so restart `cargo quest` after editing it. Keep game logic in Rust (where `cargo test` covers it) and let the page only render the `/api/state` snapshot. Keep the page self-contained: no CDN links, so it works offline and behind corporate proxies.
