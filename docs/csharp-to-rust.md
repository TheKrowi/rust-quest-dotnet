# C# → Rust cheat sheet

A one-page translation table. Keep it open while you play.

## Basics

| C# | Rust | Notes |
| --- | --- | --- |
| `var x = 5;` | `let x = 5;` | Immutable by default |
| `var x = 5; x++;` | `let mut x = 5; x += 1;` | No `++`/`--` operators |
| `const int Max = 10;` | `const MAX: i32 = 10;` | |
| `int`, `long`, `uint`, `byte` | `i32`, `i64`, `u32`, `u8` | Also `usize` for sizes and indices |
| `double`, `float`, `decimal` | `f64`, `f32`, *(crate: `rust_decimal`)* | |
| `(long)x` / implicit widening | `x as i64` / `i64::from(x)` | Never implicit |
| `cond ? a : b` | `if cond { a } else { b }` | `if` is an expression |
| `void` | `()` (the "unit" type) | |
| `$"Hi {name}"` | `format!("Hi {name}")` | `println!` to print it |
| `{x:F2}` | `{x:.2}` | |
| `string` | `String` (owned) / `&str` (borrowed) | Take `&str` as a parameter |
| `Console.WriteLine(x)` | `println!("{x}")` / `println!("{x:?}")` | `{:?}` is Debug output |

## Types

| C# | Rust |
| --- | --- |
| `record Point(int X, int Y);` | `#[derive(Debug, Clone, PartialEq)] struct Point { x: i32, y: i32 }` |
| `struct` (value type) | a struct that derives `Copy` |
| `class` with methods | `struct` + `impl` block |
| `static Point Create()` | associated function `fn create() -> Self`, called as `Point::create()` |
| `enum Color { Red, Green }` | `enum Color { Red, Green }` |
| discriminated union *(not in C#)* | `enum Shape { Circle { r: f64 }, Square(f64) }` |
| `switch` expression | `match` (must be exhaustive) |
| `x is Circle c` | `if let Shape::Circle { r } = x` |
| `T?` / `null` | `Option<T>`: `Some(x)` / `None` |
| `x?.Y` | `x?` (in a fn returning Option), `x.map(...)` |
| `x ?? y` | `x.unwrap_or(y)` / `x.unwrap_or_else(\|\| y)` |
| `throw` / `try`/`catch` | `Result<T, E>`: `Ok(x)` / `Err(e)`, with `?` to propagate |
| `catch (Exception e)` | `Box<dyn std::error::Error>` |
| `object.ToString()` | `impl Display` → `.to_string()` |

## Ownership (no C# equivalent)

| Situation | Rust |
| --- | --- |
| Pass a value and give it away | `f(value)`: a *move*, the caller can't use it any more |
| Let a function read it | `f(&value)` with `fn f(v: &T)` |
| Let a function change it | `f(&mut value)` with `fn f(v: &mut T)` |
| Need a second, independent copy | `value.clone()` |
| The rule | many `&` **or** one `&mut`, never both at once |
| `IDisposable` / `using` | automatic: `Drop` runs when the owner goes out of scope |

## Generics & interfaces

| C# | Rust |
| --- | --- |
| `interface IShape { double Area(); }` | `trait Shape { fn area(&self) -> f64; }` |
| `class Circle : IShape` | `impl Shape for Circle { ... }` |
| default interface method | default method body in the trait |
| `void F<T>(T x) where T : IShape` | `fn f<T: Shape>(x: T)` or `fn f(x: impl Shape)` |
| `IShape x` (interface reference) | `&dyn Shape` / `Box<dyn Shape>` |
| `List<IShape>` | `Vec<Box<dyn Shape>>` |
| `IComparable<T>` / `IEquatable<T>` | `PartialOrd`/`Ord` / `PartialEq`/`Eq` |
| `operator +` | `impl Add for T` |
| `implicit operator` | `impl From<X> for T` (and you get `Into` free) |
| extension methods | a trait implemented for an existing type |

## Collections & LINQ

| C# | Rust |
| --- | --- |
| `List<T>` | `Vec<T>`, written `vec![1, 2, 3]` |
| `T[]` / `Span<T>` | `[T; N]` / `&[T]` (a slice) |
| `Dictionary<K, V>` | `HashMap<K, V>` |
| `SortedDictionary<K, V>` | `BTreeMap<K, V>` |
| `HashSet<T>` | `HashSet<T>` |
| `TryGetValue` + add | `*map.entry(k).or_insert(0) += 1` |
| `.Where(...)` | `.filter(...)` |
| `.Select(...)` | `.map(...)` |
| `.SelectMany(...)` | `.flat_map(...)` |
| `.Select((x, i) => ...)` | `.enumerate().map(\|(i, x)\| ...)` |
| `.Aggregate(seed, f)` | `.fold(seed, f)` |
| `.First()` / `.FirstOrDefault(p)` | `.next()` / `.find(p)` (returns Option) |
| `.Any(p)` / `.All(p)` | `.any(p)` / `.all(p)` |
| `.Count()` / `.Sum()` | `.count()` / `.sum()` |
| `.OrderBy(k)` | collect into a Vec, then `.sort_by_key(k)` |
| `.ToList()` / `.ToDictionary()` | `.collect::<Vec<_>>()` / `.collect::<HashMap<_, _>>()` |
| `Enumerable.Range(1, 10)` | `1..=10` |
| `.Zip(other)` | `.zip(other)` |

## Concurrency

| C# | Rust |
| --- | --- |
| `Task.Run(() => ...)` | `std::thread::spawn(move \|\| ...)` |
| `await task` / `task.Result` | `handle.join().unwrap()` |
| `Parallel.ForEach` over local data | `std::thread::scope(\|s\| ...)` (or the `rayon` crate) |
| `lock (obj) { ... }` | `let guard = mutex.lock().unwrap();` (data lives inside the Mutex) |
| `Interlocked.Increment` | `AtomicUsize::fetch_add` |
| shared reference to an object | `Arc<T>` (thread-safe) / `Rc<T>` (single thread) |
| `Channel<T>` | `std::sync::mpsc::channel()` |
| `async`/`await` | `async`/`.await` + a runtime crate (`tokio`) |

## Tooling

| .NET | Rust |
| --- | --- |
| `dotnet` CLI | `cargo` |
| `.csproj` | `Cargo.toml` |
| `.sln` | a Cargo *workspace* |
| NuGet / nuget.org | crates / [crates.io](https://crates.io) |
| `dotnet build` / `run` / `test` | `cargo build` / `run` / `test` |
| `dotnet format` | `cargo fmt` |
| Roslyn analyzers | `cargo clippy` |
| `global.json` | `rust-toolchain.toml` |
| XML doc comments `///` | `///` doc comments in Markdown, `cargo doc --open` |
| xUnit `[Fact]` | `#[test]` |
