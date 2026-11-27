# 🦀 Rust Quest for .NET Developers

**Learn Rust by fixing small, broken programs, each one explained through the C# you already know.**
Earn XP, level up from *Garbage Collected* to *Certified Rustacean*, beat a boss at the end of every chapter, and collect badges to show off to your team.

```text
🦀 Rust Quest  Lv 4 · Move-Semantics Mover  245 XP  9/27 solved
   ████████████░░░░░░░░░░░░░░░░░░  115 XP to level 5
   🔥 3-day streak   👹 3/9 bosses defeated

▶ types1 · Records, Rust style  +20 XP
  Structs & Enums · C# you know: records, enums, switch expressions, the State pattern
  Edit: exercises/03_types/types1.rs

error[E0369]: binary operation `==` cannot be applied to type `Money`
```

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

3. **Open the folder in your editor** (see [Editor setup](#editor-setup)), fix the exercise shown, and save.
   `cargo quest` re-checks on every save. When everything passes, delete the `// I AM NOT DONE` line to bank your XP and move on.

## How the game works

| Mechanic | Details |
| --- | --- |
| **XP** | Each exercise is worth 10–40 XP. Bosses are worth 40–100. |
| **Bosses 👹** | The last exercise of each chapter is a bigger problem that combines everything in the chapter. |
| **Chapter bonus** | Clearing a chapter earns +25 XP and that chapter's badge. |
| **Hints 💡** | Type `h` + Enter in watch mode, or run `cargo quest hint`. A hint halves that exercise's XP, so try first. |
| **Levels** | 9 levels, from *Garbage Collected* to *Certified Rustacean*. Thresholds scale with the course, so new exercises never break them. |
| **Streaks 🔥** | Solve something on consecutive days. 3 days earns *On Fire*, 7 days earns *Habit Formed*. |
| **Badges 🏅** | One per chapter, plus *Clean Hands* (a chapter without hints), *Boss Slayer* (3 bosses), and *Ferris' Friend* (everything). |
| **Card** | `cargo quest card` prints your stats to paste into the team chat. |

Your progress lives in `.quest-progress.json` at the repository root. It's git-ignored, so it never ends up in a commit or PR.

## Commands

| Command | What it does |
| --- | --- |
| `cargo quest` | Watch mode: shows the current exercise and re-checks on save. `h` hint, `s` status, `l` list, `q` quit. |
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
| 1 | Hello, Ferris | `var`, `readonly`, implicit conversions, ternaries | `let` vs `let mut`, explicit casts, everything is an expression | The Thermostat |
| 2 | Ownership | reference types, the GC | moves, `&` and `&mut` borrows, the borrowing rule | The Order Desk |
| 3 | Structs & Enums | records, enums, switch expressions | `derive`, `impl`, enums with data, exhaustive `match` | The Order State Machine |
| 4 | No Null, No Throw | `null`, `?.`, `??`, exceptions | `Option`, `Result`, `?`, custom error enums, `Display` | The Config Loader |
| 5 | Collections | `List<T>`, `Dictionary`, `SortedDictionary`, `Span<T>` | `Vec`, slices, `HashMap` entry API, `BTreeMap` | The Grade Book |
| 6 | Traits & Generics | interfaces, `where T : IComparable`, operators | traits, default methods, `dyn` vs generics, operator traits, `From` | Vector Math |
| 7 | Iterators | LINQ, deferred execution | `filter`/`map`/`fold`, laziness, `filter_map`, `max_by_key` | The Log Analyzer |
| 8 | Lifetimes | the GC keeps things alive for you | lifetime annotations, elision, structs that borrow | The Zero-Copy Tokenizer |
| 9 | Fearless Concurrency | `Task.Run`, `lock`, `Channel<T>` | threads, `move`, scoped threads, `Arc<Mutex<T>>`, `Send`/`Sync`, channels | The Worker Pool |

Keep [docs/csharp-to-rust.md](docs/csharp-to-rust.md) open while you play: it's a one-page C# → Rust cheat sheet.

## Editor setup

- **VS Code** *(recommended)*: install the recommended **rust-analyzer** extension when prompted. `.vscode/settings.json` already registers the `exercises` package, so you get inline errors, type hints and go-to-definition in the exercises.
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
