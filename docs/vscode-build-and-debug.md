# Building, running and debugging Rust in VS Code

For Visual Studio users: what F5, Ctrl+Shift+B and breakpoints look like in Rust.

## One-time setup

1. **Open the whole project folder** in VS Code: *File → Open Folder → `rust-quest-dotnet`*. Opening a single `.rs` file is not enough: VS Code only understands the project when the folder with `Cargo.toml` is open.
2. **Install the two recommended extensions** when VS Code offers them (a popup in the bottom-right corner), or via the Extensions panel (Ctrl+Shift+X):
   - **rust-analyzer** (`rust-lang.rust-analyzer`): understands Rust. It provides the red squiggles, types on hover, go-to-definition, and the ▶ Run | Debug buttons.
   - **CodeLLDB** (`vadimcn.vscode-lldb`): the debugger behind F5 and the Debug buttons.
3. **Wait for rust-analyzer** the first time: the status bar at the bottom shows it working for a minute or two.

## Building and running

| Visual Studio | VS Code with this repo | Terminal equivalent |
| --- | --- | --- |
| Build (Ctrl+Shift+B) | **Ctrl+Shift+B** runs the tests of the exercise that's open | `cargo test --manifest-path exercises/Cargo.toml --bin tutorial4` |
| Start without debugging (Ctrl+F5) | *Terminal → Run Task → "run the current exercise"* | `cargo run --manifest-path exercises/Cargo.toml --bin tutorial4` |
| Test Explorer: Run test | the **▶ Run Test** button above a `#[test]` function | `cargo test ... --bin tutorial4 finds_the_average` |
| Error List | the **Problems** panel (Ctrl+Shift+M) | the compiler output |
| Rebuild solution | *Run Task → "build every exercise"* | `cargo build --manifest-path exercises/Cargo.toml --bins --keep-going` |

While you play, you rarely need these: the game compiles and tests your exercise every time you save. They're handy when you want to see the raw output, or to run a single test.

`cargo` is Rust's `dotnet`: `cargo build`, `cargo run` and `cargo test` mirror `dotnet build`, `dotnet run` and `dotnet test`. The `--manifest-path` and `--bin` flags are only needed because this repo keeps every exercise as a separate small program (in `exercises/`, or `exercises-ext/` for the chapters that use crates; the VS Code tasks pick the right one for the file you have open).

## Debugging

| Visual Studio | VS Code |
| --- | --- |
| Toggle breakpoint (F9) | **F9**, or click in the margin left of the line number (a red dot appears) |
| Start debugging (F5) | **F5**, then pick *"Debug the current exercise's tests"*, or click **Debug** above a `#[test]` function |
| Step over / into / out (F10 / F11 / Shift+F11) | the same keys |
| Continue (F5) / Stop (Shift+F5) | the same keys |
| Locals / Watch windows | the **VARIABLES** and **WATCH** panels on the left |
| Immediate window | the **DEBUG CONSOLE** at the bottom |
| `Debug.WriteLine(x)` | `dbg!(x);` prints the file, line, expression and value. Remove it afterwards. |
| `Debug.Assert(cond)` | `debug_assert!(cond);` (checked in debug builds only) |

**Tip:** debugging an exercise means debugging its *tests*: the tests are what call your code. So set a breakpoint in the function under test, then start *"Debug the current exercise's tests"* (or click **Debug** above one test to debug only that one).

The launch configurations live in `.vscode/launch.json`:

- **Debug the current exercise's tests**: the exercise file that's open in the editor.
- **Debug the current exercise (its main function)**: runs `fn main()` instead.
- **Debug the game itself (cargo quest)**: for contributors working on the runner.

Practise all of this in tutorial exercise **"Your first debugging session"** (chapter 0).

## When something doesn't work

- **No red squiggles, no Run | Debug buttons:** rust-analyzer isn't installed or is still starting, or you opened a file instead of the folder.
- **"Configured debug type 'lldb' is not supported":** install CodeLLDB.
- **Breakpoints are hollow circles and never hit:** you started the wrong configuration (for example "main" while the code only runs from a test), or the file isn't the one being run.
- **``linker `link.exe` not found``:** see the Windows linker note in the README.
