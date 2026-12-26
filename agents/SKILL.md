---
name: emery
description: Write, port, debug or package Emery (.ey) programs that compile to Rust. Use for Emery syntax, Ruby methods in Emery, Cargo integration and source-mapped diagnostics.
---

# Working in Emery

Emery is Rust written as Ruby: Ruby's syntax and everyday methods, with Rust's types, ownership, `Result` and crates. There is no runtime. Write it as you would write good Ruby, with types where Rust needs them.

## Write the short form

This program compiles as it stands. Everything in it is safe to copy.

```ruby
const LIMIT: usize = 25

enum State
  Ready
  Sent(String)
end

class Parcel
  attr_reader label: String, weight: usize
  state: State = State::Ready

  def initialize(label: &str, weight: usize = 1)
    @label = label.to_s
    @weight = weight
  end

  def heavy? = @weight > 20
  def price -> f64 = heavy? ? 12.5 : 4.0

  def status -> String
    case &@state
    when State::Ready then "ready"
    when State::Sent(place) then "sent to #{place}"
    end
  end

  def send_to(place: &str) -> Result<(), String>
    return Err("#{@label} is too heavy") if @weight > LIMIT
    @state = State::Sent(place.to_s)
  end
end

def size(weight: usize) -> &'static str
  case weight
  when 0 then "empty"
  when 1..5 then "small"
  else "large"
  end
end

def total(parcels: &[Parcel]) -> usize = parcels.iter().map(&:weight).sum()

def main
  parcels = [Parcel.new("tea", 3), Parcel.new("books", 24), Parcel.new("pen")]
  parcels << Parcel.new("anvil", 90)
  puts "#{parcels.count(&:heavy?)} heavy, #{total(&parcels)} kg"

  for parcel in &mut parcels
    if let Err(problem) = parcel.send_to("Rome")
      puts problem
    end
  end
  parcels.each { |parcel| puts "#{parcel.label}: #{parcel.status}, #{size(parcel.weight)}" }

  words: Vec<&str> = "to be or not to be".split.collect()
  puts words.tally["to"]
  longest = words.max_by(&:length).unwrap_or(&"none")
  step = longest.length > 2 ? 5 : 1
  left = 12
  left -= step while left > step
  puts left.between?(1, 5) ? "done" : "more"
end
```

- Between two values, write `x = a > b ? a : b`. For one statement, write `return if done` or `total += 1 unless skip`. For a table or a curve, write a `case` with ranges.
- A method with one expression is `def total -> i32 = @prices.sum`. Leave out the return type when the body has a comparison, a condition or a written value.
- Locals need no `let`, no `mut` and mostly no type. Write `mut` only before a value that a method of a library changes, as in `mut line = String.new`.
- Text is `"#{name}: #{price}"`. `p value` prints anything, `puts` what has a text form.

## Say the type where Rust asks

- **Fields and parameters** always have one: `name: &str` to look at a text, `String` to keep it, `&[Parcel]` for a list, `&Parcel` for an object. A default such as `limit = 5` stands for `limit: i32 = 5`.
- **Numbers** are `i32` unless something says otherwise. Lengths and positions are `usize`. Say it once, where the number starts: `count: usize = 0`, `for x in 0usize...112`, `const LIMIT: usize = 25`. `usize` can't go below zero, so write `a.abs_diff(b)` or `a.saturating_sub(b)`.
- **Lists from iterators**: `words: Vec<&str> = text.split.collect()`. With its type written out, Emery knows the list, and Ruby's methods work on it. Sums of a crate's values: `.iter().map { … }.sum::<i32>()`.

## Write this instead

| Ruby | Emery |
| --- | --- |
| `counts[word]` after `counts = Hash.new(0)` | `counts.fetch(word, 0)`. `counts[word] += 1` works in the method that made the hash. Elsewhere, write `*counts.entry(word).or_insert(0) += 1`. |
| `list.max`, `list.first`, `list.find { }` | The same, but an `Option`: `list.max \|\| 0`, or `if let Some(x) = list.max` |
| `first \|\| second`, both optional, `if value` | `first.or(second)`, `if value.some?`. `value \|\| 3` works where Emery knows that `value` is an `Option`, and `value.unwrap_or(3)` everywhere. |
| `list.sum` of decimal numbers | `list.iter().sum::<f64>()`, `list.iter().map(&:price).sum::<f64>()` |
| `"a" + "b"`, `text = ""` before `text << "b"` | `"#{a}#{b}"`, `text = "".to_s` |
| `text[0]`, `a, b = text.split` | `text.chars().nth(0)`, `if let Some((a, b)) = text.split_once(" ")` |
| `count / 2.0` | `count.to_f / 2.0` |
| `puts "a", list`, `"#{list}"` | `puts list` alone, `"#{list:?}"` |
| `gets`, `ARGV` | `std::io::stdin().read_line(&mut line)`, `std::env::args().skip(1)` |
| `hello` outside a class | `hello()`. In a class, a bare name calls a method of that class. |
| `x.is_a?(A)`, `Struct.new` | An `enum` and `case`, a `class` or `Data.define(x: i32)` |

Other Ruby methods on texts, numbers, lists and hashes work as you know them, without parentheses when they take nothing: `map`, `select`, `reject`, `partition`, `sort_by`, `group_by`, `uniq`, `zip`, `any?`, `all?`, `inject`, `strip`, `upcase`, `round(2)`, `merge`, `slice`. Emery has to know that the value is a text, a list or a hash. If it doesn't, the methods are Rust's, with parentheses. Every other method is Rust's too.

- `1..3` includes 3 and `1...3` doesn't, everywhere. `7 / 2` is 3 and `-7 / 2` is -3. Hashes have no order.
- `sort`, `reverse` and `sort_by` return a new list. `sort!` changes the list. A list of pairs needs parentheses: `sort_by { |(name, count)| *count }`.
- A block over a list of numbers or `&str` gets the values, over anything else references. Over an iterator such as `xs.iter()` it always gets references: `*x > 1`.

## Errors and ownership

- A method that can fail returns `Result<T, E>` and passes errors on with `?`: `text = std::fs::read_to_string(path)?`. End with `Ok(value)`, or with `Ok(())` below a last line that ends in `?`. `call() rescue 0` replaces an error with a value. `rescue std::io::Error => error` at the end of a method, or in `begin … end`, handles the errors of `?`. `raise "text"` stops the program.
- Passing a value gives it away. Write `&` to lend it, `&mut` to let a method change it. Look at who owns a value before you copy it with `clone()`.
- `f &item` lends, `f & item` is bitwise and. `f(x + y).round` rounds the result, `f (x + y).round` the argument.

## Classes, modules and blocks

- `include Label` takes in a module of methods, `extend` adds class methods, `prepend` wraps a method and goes on with `super`. A module with a typed `def` without a body is a trait. Use `trait` for type parameters. `def self.find` is a class method. `private` hides what follows.
- Open a class again in the same file with `class Cart`, from another one with `class ::Cart`. Fields and `initialize` stay in the first one.
- In a signature, `FnOnce(i32) -> String` and `Iterator<Item = i32>` need no `impl`. `&block: FnMut(i32)` takes a block for `yield`. Lambdas are `->(x: i32) { x * 2 }`.
- A framework's macro implements words such as `before_action`. Read the version you have before you assume that a Ruby API exists. A library can ship a guide of its own: `emery skill status` lists those of the project, and `emery skill show NAME` prints one. Install one only when you are asked to.

## Files and commands

- `emery file.ey` runs a script. In a package, use `emery check`, `emery test --test NAME`, `emery run`, `emery build --release`. `emery new NAME` starts one, with `--lib` for a library. Dependencies are Cargo's, in `Cargo.toml`.
- Edit the `.ey` file. The `.rs` file beside it starts with `// @generated by emery` and is written again. Leave Rust without that line alone.
- `require "name"` brings in a library's public names, `require std::sync::Arc` one name, `require_relative "../config/routes"` a file, `autoload "app/*"` a tree of classes.
- When an error is unclear, read the Rust: `emery emit file.ey`, or `emery emit --project src/file.ey` when other files matter.
- `emery verify file.ey --property 'safe?'` proves a small function on whole numbers for every input, with Lean or Kani. Say what was checked, and count a timeout as not checked.
