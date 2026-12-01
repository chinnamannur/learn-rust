# Phase 02: Data Types

A data type decides what values a variable can hold and what you can do with them.

* **Scalar types** hold a single value: integer, float, bool, char.
* **Compound types** group several values: tuples and arrays (not covered in these exercises yet).

---

## Integers

* Signed: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`
* Unsigned: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
* The default is `i32`.
* `isize` / `usize` match the platform (8 bytes on a 64-bit machine). `usize` is used for indexing and lengths.

```rust
let x: i32 = 14;
let y: u8 = 12_u8;      // type suffix
```

### Overflow

What happens when a value goes past the type's range (e.g. `255_u8 + 1`):

* Plain `+`: **panics** in debug builds, **wraps** in release builds.
* Use an explicit method to choose the behaviour:

| Method | Behaviour | `255_u8` + 1 |
|---|---|---|
| `wrapping_add` | wraps around | `0` |
| `checked_add` | returns `Option`: `Some(value)` or `None` on overflow | `None` |
| `saturating_add` | clamps at MIN or MAX | `255` |
| `overflowing_add` | returns `(wrapped_value, did_overflow)` | `(0, true)` |

---

## Floats

* `f32` and `f64`. The default is `f64`.
* Floats are binary approximations, so precision errors are normal:

```rust
let a: f64 = 0.1 + 0.2;
println!("{}", a);       // 0.30000000000000004
```

Never compare floats with `==`. Check that the difference is smaller than a small tolerance instead.

---

## Boolean

* `true` or `false`
* 1 byte

## char

* A single Unicode character in **single quotes**: `'a'`, `'😀'`
* 4 bytes, because it holds any Unicode scalar value, not just ASCII.

---

## Converting types with `as`

```rust
let f: f32 = 12.64;
let n: u32 = f as u32;        // 12 (decimals are cut off)
let c: i32 = 'a' as i32;      // 97
```

* Float to int truncates, and out-of-range values saturate (`-1.0 as u32` is `0`).
* Int to a smaller int wraps (`300_i32 as u8` is `44`).
* Going the other way, only `u8 as char` is allowed. Other numbers need `char::from_u32`.

---

## String vs &str

| | `String` | `&str` |
|---|---|---|
| Ownership | owns its text | borrowed view of text owned elsewhere |
| Mutable | yes (when declared `mut`) | no |
| Can grow | yes | no |
| Where the text lives | heap | wherever the owner keeps it: the binary (string literals), the heap (a slice of a `String`), or the stack |
| The variable itself holds | pointer + length + capacity | pointer + length |

Both variables are fixed size. What varies is the length of the text they point to.

A `&str` avoids allocating memory, which is why it is cheap to create and pass around.

```rust
let s: &str = "hello world";            // string literal, a &str
let mut a = String::from("hello");      // owned String
a.push_str(" world");
a.push('!');
```

### Converting

```rust
let owned: String = "hi".to_string();   // &str -> String  (also String::from)
let view: &str = owned.as_str();        // String -> &str
```

A `&String` can be passed where a `&str` is expected (deref coercion):

```rust
fn hello(s: &str) { println!("{}", s); }
hello(&owned);
```

### Getting characters

```rust
let s = String::from("hello");
// s[2]                                  // error: Strings cannot be indexed by number
println!("{}", &s[0..2]);                // "he"   slice by BYTES
println!("{:?}", s.chars().nth(2));      // Some('l')  by character
println!("{}", s.chars().count());       // 5
```

Slicing uses **byte** positions. On non-ASCII text, a slice that cuts through a multi-byte character panics. Use `.chars()` when you need characters.
