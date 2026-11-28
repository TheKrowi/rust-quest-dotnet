# 🦀 Rust Quest for .NET Developers

**Learn Rust by fixing small, broken programs, each one explained through the C# you already know.**
Earn XP, level up from *Garbage Collected* to *Certified Rustacean*, beat a boss at the end of every chapter, and collect badges to show off to your team.

![Rust Quest: the world map of chapters on the left, the current exercise with its C# vs Rust lesson on the right](docs/screenshot.jpg)

`cargo quest` opens the game in your browser. You get a world map of chapters, your crab Ferris on the current exercise, an XP bar, badges and live results. Every time you save the exercise in your editor, it compiles and tests your code and shows the result straight away. Confetti included.

This course is for professional C# developers. It skips "what is a variable" and spends its time on what is actually new: ownership, borrowing, lifetimes, enums with data, traits, and fearless concurrency.

## Quick start (Windows)

1. **Install Rust** (one time):

   ```powershell
   winget install Rustlang.Rustup
   ```

   Open a **new** terminal afterwards so `cargo` is on your PATH.
   On macOS and Linux, use [rustup.rs](https://rustup.rs) instead and skip to step 2.

   **Windows needs a linker.** By default Rust uses Microsoft's C++ linker (`link.exe`). The winget
   install doesn't warn you if it's missing: the first build just fails with
   ``error: linker `link.exe` not found``. Pick one:

   - **You have Visual Studio with the "Desktop development with C++" workload:** nothing to do.
   - **You don't, and you can't or don't want to install it:** switch to Rust's GNU toolchain. It brings
     its own linker, needs no admin rights, and works fine for this course:

     ```powershell
     rustup toolchain install stable-x86_64-pc-windows-gnu
     rustup set default-host x86_64-pc-windows-gnu
     ```

   - **You want the standard setup** (recommended for real Windows/C++ interop work later): install the
     Visual Studio Build Tools with the C++ workload. That's several GB and needs admin rights:

     ```powershell
     winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```

2. **Clone and play**:

   ```powershell
   git clone https://github.com/TheKrowi/rust-quest-dotnet.git
   cd rust-quest-dotnet
   cargo quest
   ```

   The first run installs the stable toolchain (set in `rust-toolchain.toml`) and compiles the runner. It takes a minute.
   Then the game opens in your browser at `http://127.0.0.1:7878`. Keep the terminal open: it runs the game.

3. **Click "Open in VS Code"** (or open the folder in your editor, see [Editor setup](#editor-setup)), fix the exercise, and save.
   The game re-checks on every save. When everything passes, delete the `// I AM NOT DONE` line to bank your XP and move on.

Prefer the terminal? `cargo quest watch` plays the same game without a browser.

### Never written a line of Rust?

That's exactly who this is for. Chapter 0, **How to Play**, teaches you the game itself in four tiny exercises:

1. **Your first save:** change one word, save, and watch the game react.
2. **Your first compiler error:** how to read Rust's error messages (they usually tell you the fix).
3. **Your first debugging session:** find a logic bug with `dbg!` and with breakpoints in the VS Code debugger.
4. **The Gatekeeper:** a mini-boss with three problems that show up one after another, and a recipe for fixing them.

Whenever your code doesn't pass, the **🧭 What's wrong** box explains the first problem in plain English: which line, what Rust suggests, and what it means in C# terms. Click **❓ How to play** at the top of the game at any time for a refresher, including what to expect from VS Code the first time.

## How the game works

| Mechanic | Details |
| --- | --- |
| **XP** | Each exercise is worth 10–40 XP. Bosses are worth 40–100. |
| **Warm-ups 🎯** | Bonus questions next to an exercise, in the browser game: 🔮 *predict* what a snippet does, 🔎 *guess why* an exercise fails before you fix it, or 🧩 *arrange* shuffled lines into a program that works. Predictions are one shot: think first, then lock in. Every answer is checked against the real compiler. |
| **Bosses 👹** | The last exercise of each chapter is a bigger problem that combines everything in the chapter. |
| **Chapter bonus** | Clearing a chapter earns +25 XP and that chapter's badge. |
| **Hints 💡** | The 💡 Hint button (or `cargo quest hint`). A hint halves that exercise's XP, so try first. |
| **Levels** | 9 levels, from *Garbage Collected* to *Certified Rustacean*. Thresholds scale with the course, so new exercises never break them. |
| **Streaks 🔥** | Solve something on consecutive days. 3 days earns *On Fire*, 7 days earns *Habit Formed*. |
| **Badges 🏅** | One per chapter, plus *Clean Hands* (a chapter without hints), *Boss Slayer* (3 bosses), and *Ferris' Friend* (everything). |
| **Card** | The 📋 Share button (or `cargo quest card`) copies your stats to paste into the team chat. |

Your progress lives in `.quest-progress.json` at the repository root. It's git-ignored, so it never ends up in a commit or PR.

The game server only listens on `127.0.0.1` (your own machine), rejects requests from other websites, and never writes your source files.

## Commands

| Command | What it does |
| --- | --- |
| `cargo quest` | Opens the game in your browser. `cargo quest ui --no-open` starts it without opening a browser. |
| `cargo quest watch` | The terminal version: shows the current exercise and re-checks on save. `h` hint, `s` status, `l` list, `q` quit. |
| `cargo quest verify` | Check every remaining exercise once, in order. |
| `cargo quest hint [exercise]` | Show a hint. Halves that exercise's XP. |
| `cargo quest status` | Level, XP, streak, bosses and badges per chapter. |
| `cargo quest list` | Every chapter and exercise with its status. |
| `cargo quest run <exercise>` | Check one exercise, also out of order. |
| `cargo quest reset <exercise>` | Restore an exercise to its original broken state (uses `git checkout`). |
| `cargo quest name "Your Name"` | Set the name on your card. |
| `cargo quest card` | Print your shareable stats card. |

## The map

| # | Chapter | The C# you know | The Rust you'll learn | Boss |
| --- | --- | --- | --- | --- |
| 0 | How to Play | `dotnet build`, the Error List, xUnit, F5 | how the game works, reading compiler errors and test failures, debugging | The Gatekeeper |
| 1 | Hello, Ferris | `var`, `readonly`, implicit conversions, ternaries | `let` vs `let mut`, explicit casts, everything is an expression | The Thermostat |
| 2 | Ownership | reference types, the GC | moves, `&` and `&mut` borrows, the borrowing rule | The Order Desk |
| 3 | Structs & Enums | records, enums, switch expressions | `derive`, `impl`, enums with data, exhaustive `match` | The Order State Machine |
| 4 | No Null, No Throw | `null`, `?.`, `??`, exceptions | `Option`, `Result`, `?`, custom error enums, `Display` | The Config Loader |
| 5 | Collections | `List<T>`, `Dictionary`, `SortedDictionary`, `Span<T>` | `Vec`, slices, `HashMap` entry API, `BTreeMap` | The Grade Book |
| 6 | Strings & Text | `string`, `StringBuilder`, `.Length`, `Substring` | `String` vs `&str`, UTF-8, `chars()`, `char_indices()` | The Slug Generator |
| 7 | Traits & Generics | interfaces, `where T : IComparable`, operators | traits, default methods, `dyn` vs generics, operator traits, `From` | Vector Math |
| 8 | Closures | lambdas, `Func<>`, `Action<>`, events | `Fn`/`FnMut`/`FnOnce`, `move`, boxed closures | The Event Bus |
| 9 | Iterators | LINQ, deferred execution | `filter`/`map`/`fold`, laziness, `filter_map`, `max_by_key` | The Log Analyzer |
| 10 | Lifetimes | the GC keeps things alive for you | lifetime annotations, elision, structs that borrow | The Zero-Copy Tokenizer |
| 11 | Smart Pointers | objects on the heap, shared references | `Box`, `Rc`, `RefCell`, runtime borrow checks | The Shared Shopping Cart |
| 12 | Fearless Concurrency | `Task.Run`, `lock`, `Channel<T>` | threads, `move`, scoped threads, `Arc<Mutex<T>>`, `Send`/`Sync`, channels | The Worker Pool |
| 13 | Modules & Crates | namespaces, `public`/`internal`/`private`, `using` | `mod`, `pub`, `pub(crate)`, paths, `use`, re-exports, preludes | The Tidy Storefront |
| 14 | Testing | xUnit, `Assert`, `Assert.Throws`, Stryker | `#[test]`, `assert_eq!`, `#[should_panic]`, tests returning `Result`, mutation testing | Catch the Mutants |
| 15 | Files & Command Line | `File.ReadAllText`, `string[] args`, `TextWriter` | `std::fs`, `io::Result`, `env::args`, testable output with `impl Write` | The Word Counter CLI |
| 16 | Macros | `string.Format`, `nameof`, source generators | compile-time checked formatting, `macro_rules!`, repetition, `stringify!` | The Guard Clause Macro |
| 17 | Async & Await | `async`/`await`, `Task.WhenAll`, `Task.WhenAny`, timeouts | lazy futures, `.await`, tokio, `tokio::spawn`, `join!`, `timeout` | The Status Page |
| 18 | JSON with serde | System.Text.Json, `[JsonPropertyName]`, polymorphic JSON | `#[derive(Serialize, Deserialize)]`, `rename_all`, `default`, tagged enums | The Event Feed |
| 19 | Capstone: Sprint Board | everything so far | a real command-line sprint board in three parts: model, reports, CLI | The Sprint Board CLI |

Chapters 17 to 19 use two well-known crates (Rust's NuGet packages): **tokio** for async and **serde** for JSON. They live in a separate package, `exercises-ext/`, so everything before them works offline. The first exercise of chapter 17 downloads and compiles them once, which takes a minute or two (behind a company proxy, cargo needs the same proxy settings as your other tools).

Keep [docs/csharp-to-rust.md](docs/csharp-to-rust.md) open while you play: it's a one-page C# → Rust cheat sheet.

## Editor setup

- **VS Code** *(recommended)*:
  1. Open the **whole project folder** (File → Open Folder → `rust-quest-dotnet`), not a single file. Otherwise VS Code doesn't understand the Rust code.
  2. Install the recommended **rust-analyzer** extension when VS Code offers it (a popup in the bottom-right corner).
  3. The first time, rust-analyzer takes a minute or two to start: watch the status bar at the bottom.
  4. From then on, mistakes get a red squiggle when you save. Hover over it to read the error, press **Ctrl+Shift+M** for the list of problems, or **Ctrl+.** for quick fixes.

  5. **Build, run and debug:** Ctrl+Shift+B tests the exercise that's open, and F5 debugs it (install the recommended **CodeLLDB** extension). [docs/vscode-build-and-debug.md](docs/vscode-build-and-debug.md) maps every Visual Studio habit (F5, F9, Locals, `Debug.WriteLine`) to VS Code.

  `.vscode/settings.json` already registers the `exercises` package, so you get inline errors, type hints and go-to-definition. The game's "Open in VS Code" button asks your browser for permission the first time: click *Open*.
- **RustRover** (JetBrains, free for non-commercial use): open the root folder, then attach `exercises/Cargo.toml` as a Cargo project.
- **Visual Studio**: Rust support is limited. Use one of the above for this course.

Tip for Rider/ReSharper fans: rust-analyzer's *inlay hints* show the inferred types, a bit like `var` tooltips that never go away.

## Playing as a team

- Agree on a pace, say one chapter a week, and post your `cargo quest card` in your team channel every Friday.
- Do the bosses as a mob-programming session: one driver, everyone else helps.
- Finished? Write an exercise for the next chapter. See [CONTRIBUTING.md](CONTRIBUTING.md). Async/await, smart pointers, modules and FFI with .NET are all waiting for an author.

## Stuck?

- Read the compiler error **slowly**. Rust's errors usually tell you the fix, and `rustc --explain E0382` (with your error code) gives a full explanation.
- `cargo quest hint` (costs XP)
- Peek at `solutions/` (costs pride)
- The free official book: <https://doc.rust-lang.org/book/>

## Credits & license

Inspired by the format of [rustlings](https://github.com/rust-lang/rustlings) (MIT). All exercises and code in this repository are original.
Ferris the crab is the unofficial Rust mascot, by Karen Rustad Tölva (public domain).
Licensed under the [MIT License](LICENSE).
