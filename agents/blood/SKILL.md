---
name: blood
description: Write, debug and build Blood (.blood) programs. Use for Blood's syntax, its standard library, its errors and fast code.
---

# Working in Blood

Blood is a systems language with its own compiler and library. It checks ownership at compile time, with no garbage collector and no lifetime parameters. A function's signature says which services it needs, such as standard output, and which errors it can fail with. There is no semicolon, no `let mut`, no `::`, no `as` and no import.

## Write it like this

This program compiles as it stands. Everything in it is safe to copy.

```blood
namespace post

const LIMIT: u64 = 25

enum State { Ready, Sent(str) }

struct Parcel {
    label: str
    weight: u64 = 1
    state: State = .Ready
}

struct TooHeavy { label: str }

fn Parcel.heavy(p: Parcel) -> bool { p.weight > 20 }

fn Parcel.price(p: Parcel) -> f64 { if p.heavy() { 12.5 } else { 4.0 } }

fn Parcel.status(p: Parcel) -> str {
    match p.state {
        .Ready => "ready",
        .Sent(place) => "sent to $place",
    }
}

fn Parcel.send_to(mut p: Parcel, place: str) fails { TooHeavy } {
    if p.weight > LIMIT { fail TooHeavy { label: p.label.clone() } }
    p.state = .Sent(place.clone())
}

fn size(weight: u64) -> str {
    match weight {
        0 => "empty",
        w if w <= 5 => "small",
        _ => "large",
    }
}

fn total(parcels: [Parcel]) -> u64 {
    let sum: u64 = 0
    for p in parcels { sum += p.weight }
    sum
}

fn run() needs { std.sys.Stdio } fails { std.sys.IoError } {
    let parcels: Vec<Parcel> = [Parcel { label: "tea", weight: 3 }, Parcel { label: "books", weight: 24 }, Parcel { label: "pen" }]
    parcels.push(Parcel { label: "anvil", weight: 90 })
    let heavy = parcels.filter { p => p.heavy() }.len()
    let out = std.bytes.Bytes.new()
    out.push_str("$heavy heavy, ${total(parcels)} kg\n")

    for p in mut parcels {
        try { p.send_to("Rome")? } catch { TooHeavy { label } => out.push_str("$label is too heavy\n") }
    }
    for p in parcels { out.push_str("${p.label}: ${p.status()}, ${size(p.weight)}, ${p.price()}\n") }

    let counts: Map<str, u64> = Map.new()
    for word in "to be or not to be".split(" ") { counts.insert(word.clone(), (counts.get(word) ?? 0) + 1) }
    out.push_str("to: ${counts.get("to") ?? 0}\n")

    let left: i32 = 12
    let step = if left > 10 { 5 } else { 1 }
    while left > step { left -= step }
    let squares = [n * n for n in 1..=5 if n != 3]
    out.push_str("$left ${squares[1]}\n")

    for i in 0..4u32 { out.push_u32_le(i * 256) }
    std.sys.Stdio.write_out(out)?
}

pub fn main() -> u8 needs { std.sys.Stdio } {
    try {
        run()?
        0
    } catch {
        std.sys.IoError { .. } => 1,
    }
}
```

- Between two values, write `let x = if a > b { a } else { b }` on one line. For a table or a curve, write a `match` with guards, as in `size`, or a `const` array.
- `if` and `match` are expressions, and the last expression of a function is its result. `return` leaves early. A struct literal can't stand in the header of an `if`: give it a `let` first.
- `//` starts a comment. `/* */` is refused. One statement stands on a line, and a line that goes on starts with its operator: `&& b < 3`.
- `pub` exports an item or a field. A file starts with `namespace NAME`, and everything in it can be used by its short name.

## Say the type where Blood asks

- **Parameters, fields and constants** always have one. Locals take theirs from the value.
- **A bare number needs a type from somewhere:** `let count: u64 = 0`, `let x: i64 = -7`, `const LIMIT: i64 = 25`. Next to a value with a type it needs none: `x + 1`, `x == 0`. The error for this is `untyped_literal`.
- **Numbers** are whole unless something says otherwise: `u8` to `u64` and `i8` to `i64`. Lengths and positions are `u64`, and there is no `usize`. `for i in 0..9` counts in `u64`. For another type, say it at the end, `for x in 0..9i32`, or use a value that has it, `0..LIMIT`. `1..=5` includes 5.
- **Both sides have the same type.** Convert with `x.to_i64()`, `x.to_u32()`, `x.to_f64()`. Only a comparison takes two widths of unsigned numbers. A conversion never traps: a whole number that doesn't fit wraps, and a decimal one stops at the limit.
- **Overflow traps**, also below zero in `u64`. So calculate in `i64` or `i32` where a value can be negative. `/` cuts toward zero, and `%` takes the sign of the left side.
- **Decimal numbers** are `f32` and `f64`, with `sqrt`, `hypot`, `atan2`, `sin`, `cos`, `floor`, `round`, `clamp`, `rem_euclid` and `std.f64.PI`: `(x * x + y * y).sqrt()`. Whole ones have `n.abs()`, `std.num.min(a, b)`, `std.num.max(a, b)` and `std.num.clamp(n, 0, 9)`.
- **Lists:** `[1, 2, 3]` is a fixed array `[T; 3]`, and with a type it is a list that grows: `let xs: Vec<u32> = [1, 2, 3]`. `Vec.filled(n, 0)` has `n` zeros. `const CURVE: [(i64, i64); 2] = [(0, 5), (10, 9)]` is a table of pairs, read with `let (x, y) = CURVE[i]` or `CURVE[i].1`. A position is a `u64`: `xs[i.to_u64()]`.

## Write this, not that

| Write | Not |
| --- | --- |
| `let i: u64 = 0`, then `i += 1` | `let mut` |
| `.Some(x)`, `.None`, `.Ready` | `Some(x)`, `State::Ready` |
| `if x is .Some(v) && v > 0 { }`, `let .Some(v) = x else { return }` | `if let` |
| `f(x) ?? 0` for an `Option` or a failure | `unwrap_or` |
| `match n { 0 => a, n if n < 9 => b, _ => c }` | Ranges as patterns |
| `n is 0 \| 3` | `matches!` |
| `x.to_u64()`, `xs.len()` | `x as u64`, `xs.len` |
| `"$name has ${p.weight + 1} kg"` | `"$p.weight"`, `format!`, `+` between texts |
| `xs.filter { x => x.ok }`, `[x * 2 for x in xs if x > 1]` | `\|x\|`, `xs.iter()` |
| `@derive(Copy, Eq) struct P { x: i32, y: i32 }` | `#[derive]`, `copy struct` |
| `fn P.sum(p: P) -> i32 { p.x + p.y }`, called `p.sum()` | `impl P` |
| `Map.new()`, `m.insert(k, v)`, `m.get(k) ?? 0` | `m[k]` |

## Ownership, services and errors

- A parameter only looks at its value. `mut x: T` may change it and `move x: T` takes it, and the call says so too: `fill(mut grid)`, `keep(move x)`. The value before the dot needs neither: `grid.put(3)`.
- `for x in xs` looks at each item, `for x in mut xs` changes it in place, `for x in move xs` takes it.
- `@derive(Copy)` copies small values. Everything else moves, or is copied where you write `.clone()`.
- `fn f(x: T) -> U needs { S } fails { E }`: the result comes first. `fail E { .. }` fails, `?` passes an error on, `??` replaces it, and `try { .. } catch { E { .. } => .. }` handles it.
- Standard output is the service `std.sys.Stdio`. `main` and every function that writes say `needs { std.sys.Stdio }`. `main` returns `u8`, the exit status.

## Output

Build all bytes in one buffer and write it once: `let out = std.bytes.Bytes.with_capacity(size)`, then `push_byte(u8)`, `push_bytes([u8])`, `push_str(text)`, `push_u32_le(n)` (also 16, 24 and 64, and `_be`), and at the end `std.sys.Stdio.write_out(out)?`. `push_u64(n)` and `push_i64(n)` write the number as text.

## Fast code

- Reserve the size of a buffer first, and use it again after `clear()`. Borrow with `xs[i]`: `xs.get(i)` and `xs.slice(a, b)` copy.
- `+`, `-`, `*` and positions are checked in release builds too. `@overflow(wrap)` above a function turns its overflow checks off, for arithmetic that wraps on purpose.
- `@inline` above a small function is a hint, and `@inline(always)` forces it. Split a short fast path from a `@cold` slow one.
- `std.simd` has vectors such as `simd<f32, 8>`. `std.tasks.par_for_chunks_mut` works on parts of a list in parallel.
- A release build is `blood build --release --opt 3`, for processors with AVX2.

## Files and commands

- A program is a package: a folder with `package.blood`, as in `Package { name: "post", entry: "post.main" }`, and the source beside it.
- `blood check` finds errors, `blood lint` finds style, `blood build -o NAME` compiles, `blood run` runs. Fix the first error first.
- `blood guide std` prints the library's signatures on one page, `blood guide language` the language, `blood guide list` the other topics. `blood map --sig 'std.f64.*'` finds a function by its name.
