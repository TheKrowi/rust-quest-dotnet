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

## Adding a chapter

Add a `[[chapter]]` entry to `info.toml` with an `id` (the folder name), a `title`, the `csharp` concepts it maps onto, and a `badge` name. Every chapter needs at least one boss: `cargo test -p quest` enforces that.

## Wanted: chapters and exercises

Good first contributions, in rough order of how much .NET developers will ask for them:

- **Async/await**: `async fn`, futures vs `Task`, tokio basics. This needs `tokio` as the first external dependency in `exercises/Cargo.toml`.
- **Smart pointers**: `Box`, `Rc<RefCell<T>>`, interior mutability, a doubly linked list (it's a rite of passage).
- **Modules & crates**: `mod`, `pub`, `use`, workspaces vs solutions/projects, `Cargo.toml` vs `.csproj`.
- **Testing**: unit tests vs integration tests vs doctests, compared to xUnit.
- **Closures & `Fn` traits**: `Func<>`/`Action<>` vs `Fn`/`FnMut`/`FnOnce`.
- **Interop**: calling Rust from C# through a C ABI (`extern "C"`, `[DllImport]`/`LibraryImport`).
- **Macros**: `macro_rules!` vs source generators.

## Working on the runner

```powershell
cargo test -p quest
cargo clippy -p quest
cargo fmt
```

Keep the runner dependency-light and cross-platform. Many players are on Windows and PowerShell, so don't add shell scripts.

The browser UI lives in `quest/assets/index.html` and is compiled into the binary with `include_str!`, so restart `cargo quest` after editing it. Keep game logic in Rust (where `cargo test` covers it) and let the page only render the `/api/state` snapshot. Keep the page self-contained: no CDN links, so it works offline and behind corporate proxies.
