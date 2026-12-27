---
name: rattle
description: Write, debug and build Rattle (.rt) programs without proofs. Use for Rattle's syntax, its Rust dialect, its standard library and fast code.
---

# Working in Rattle

Rattle looks like Rust and should feel familiar if you know it. Each value has one owner, who lends it to many readers with `&` or to one writer with `&mut`, and the language has structs, enums, pattern matching, generics, traits and closures. The compiler and the standard library are Rattle's own. Rattle can also prove a program correct. Programs here are built without proofs, so write no contracts, no `specs/` and no `proofs/`.

## Write it like this

This program compiles as it stands. Everything in it is safe to copy.

```rattle
#![dialect(Rust)]

use std::collections::HashMap;
use std::io::{self, Write};

const LIMIT: usize = 25;

enum State {
    Ready,
    Sent(String),
}

struct Parcel {
    label: String,
    weight: usize,
    state: State,
}

impl Parcel {
    fn new(label: &str, weight: usize) -> Self {
        Parcel { label: label.to_string(), weight, state: State::Ready }
    }

    fn is_heavy(&self) -> bool {
        self.weight > 20
    }

    fn price(&self) -> f64 {
        if self.is_heavy() { 12.5 } else { 4.0 }
    }

    fn status(&self) -> String {
        match &self.state {
            State::Ready => "ready".to_string(),
            State::Sent(place) => format!("sent to {place}"),
        }
    }

    fn send_to(&mut self, place: &str) -> Result<(), String> {
        if self.weight > LIMIT {
            return Err(format!("{} is too heavy", self.label));
        }
        self.state = State::Sent(place.to_string());
        Ok(())
    }
}

fn size(weight: usize) -> &'static str {
    match weight {
        0 => "empty",
        1..=5 => "small",
        _ => "large",
    }
}

fn total(parcels: &[Parcel]) -> usize {
    parcels.iter().map(|p| p.weight).sum()
}

fn main() -> io::Result<()> {
    let mut parcels = vec![Parcel::new("tea", 3), Parcel::new("books", 24)];
    parcels.push(Parcel::new("anvil", 90));
    let heavy = parcels.iter().filter(|p| p.is_heavy()).count();
    println!("{heavy} heavy, {} kg", total(&parcels));

    for parcel in &mut parcels {
        if let Err(problem) = parcel.send_to("Rome") {
            println!("{problem}");
        }
    }
    for p in &parcels {
        println!("{}: {}, {}, {}", p.label, p.status(), size(p.weight), p.price());
    }

    let mut counts = HashMap::new();
    for word in "to be or not to be".split(' ') {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("to: {}", counts["to"]);

    let mut left = 12;
    let step = if left > 10 { 5 } else { 1 };
    while left > step {
        left -= step;
    }
    println!("{left}");

    let mut out = Vec::with_capacity(16);
    for i in 0..4u32 {
        out.extend_from_slice(&(i * 256).to_le_bytes());
    }
    io::stdout().write_all(&out)
}
```

- `#![dialect(Rust)]` on the first line is the easiest way to start: ordinary Rust is a program in this dialect, with no other edit. The prelude of Rust 2024 is in scope.
- Between two values, write `let x = if a > b { a } else { b };` on one line. For a table or a curve, write a `match` with ranges, or a `const` array of points.
- `if` and `match` are expressions, and the last expression of a function is its result. `if let`, `let .. else`, `matches!`, `?`, iterator chains, slices, `const` and `static` tables and `const fn` work as you know them.

## The two dialects

| | With `#![dialect(Rust)]` | Without it: plain Rattle |
| --- | --- | --- |
| `a + b`, `a[i]`, `a / b`, `a << n` | Overflow and a bad index panic | Nothing checks them at run time. The proof would, and without one a mistake is undefined behavior. |
| `n as u8` | Truncates. A float to an integer saturates. | The number has to fit |
| `struct S`, `T`, closures and `dyn` that go out of scope | Dropped, as in Rust | An error, unless you write `#[derive(Drop)]`, `T: Drop`, `impl Fn(u8) + Drop` or `Box<dyn S + Drop>`. `Copy` types are fine. |
| `f32` and `f64` | May be a NaN | `std::num::MaybeNan<f64>` allows a NaN |

The two can call each other, and a module picks its own: `mod fast { #![dialect(Rattle)] .. }`. Use `wrapping_add` and the like where you want wrapping.

## Say the type where Rust asks

- **Fields and parameters** always have one: `&str` to look at a text, `String` to keep it, `&[Parcel]` for a list, `&Parcel` for an object. Locals take theirs from the value.
- **Numbers** are `i32` unless something says otherwise. Lengths and positions are `usize`. Say it once, where the number starts: `let mut count = 0usize;`, `for i in 0..LIMIT`. `usize` can't go below zero, so write `a.abs_diff(b)` or `a.saturating_sub(b)`, or calculate in `i32` and cast at the end.
- **Decimal numbers** are `f64`, and never mix with whole ones: `count as f64 / 2.0`. `sqrt`, `hypot`, `atan2`, `sin`, `powi`, `round`, `clamp`, `rem_euclid` and `std::f64::consts` are there.
- **Lists from iterators**: `let words: Vec<&str> = text.split(' ').collect();`. Sums: `.sum::<i32>()`.

## Output

`println!` is for text. For bytes, fill one buffer and write it at once: `let mut out = Vec::with_capacity(size);`, `out.extend_from_slice(&n.to_le_bytes());`, `io::stdout().write_all(&out)?` with `use std::io::{self, Write};`. `BufWriter::new(io::stdout().lock())` works too, and needs a `flush()?` at the end.

## Fast code

Write the plain version first, measure, and drop what makes no difference. Look for speed in this order: the algorithm and the layout of the data, allocation, branches, SIMD, threads.

- Keep a hot loop in a function of its own, move cold paths out of it, and copy fields to locals before it. `#[inline(always)]` usually removes the call of a small helper.
- Allocate once, before the loop. To use a vector again, call `clear` and `extend_from_slice`: `clone_from` keeps no buffer.
- `std::simd::Simd<T, N>` is a vector with `N` lanes, a power of two up to 64, whose operators work on all lanes at once: integers wrap, and a comparison gives a `Mask`. Casts from or to floats, integer `/` and `%`, and swizzles whose indices aren't literals go one lane at a time.
- `sin`, `exp` and the like on a `Simd` of floats usually beat a loop over the lanes.
- Threads are `std::thread::scope` and `spawn` as in Rust, over parts of a slice from `split_at_mut` or `chunks_mut`.
- A release build is `-O3 --whole-program`, which optimizes the program together with the library. The code is for processors with AVX2. With `-O3`, the compiler names each function that a pass gave up on. Make such a function smaller.

## What differs from Rust

- A panic ends the process at once with `SIGILL`. Nothing unwinds, and no destructor runs.
- `str`, `[T]` and `dyn Trait` aren't types of their own. `&str`, `&[T]`, `Box<[T]>` and `Box<dyn Trait>` are fine.
- There is no `static mut`, `union`, `asm!`, `core::arch` or `include_bytes!`, no procedural macro, no build script and no package manager.
- The library has most of the usual types and lacks some of their rarer methods. When the compiler doesn't find one, write the loop.
- A call takes the first method that fits, and the library's own comes before one of your trait. If it takes the wrong one, call it as `Trait::name(&value)`.
- `note: this build checks no proof, so no theorem covers it` appears after every build here. It isn't an error.

## Files and commands

- A program is one crate. Its root is a `.rt` file with `fn main()`, which may return nothing, `io::Result<()>` or a `std::process::ExitCode`. `mod name;` finds `name.rt`.
- `rattle build --unproved` compiles, without Bazel. It takes `--crate-name NAME`, `--output FILE` and the crates of the standard library one by one, so use the script of your project if there is one. Without `-O3` it makes a dev build, which compiles faster and runs slower. `rattle --help` lists the options.
- The compiler's errors name the file, the line and the reason. Fix the first one first.
