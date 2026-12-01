# Phase 01: Variables, Constants, Shadowing, Scope

Files `ex01.rs` to `ex21.rs` demonstrate everything below. Run one with `rustc exNN.rs && ./exNN`.
Some files fail to compile on purpose, because the compiler error is the lesson.

---

## Variables

### 1. The compiler must be able to infer the type

```rust
fn main() {
    let x;
}
```

This gives a "type annotations needed" error (E0282), because nothing tells the compiler what `x` is.

Two ways to fix it:

```rust
let x: i32;      // annotate the type
```

```rust
let x;
x = 5;           // type inferred from the later assignment
```

### 2. Uninitialised variables

* Declared but never used: **warning** (unused variable).
* Used before it has a value: **error** (E0381, `used binding isn't initialized`).

```rust
fn main() {
    let s: &str;
    println!("{}", s);   // error: s has no value yet
}
```

Prefix the name with `_` (`_x`) to silence the unused warning. `_x` is still a normal variable.

### 3. Variables are immutable by default

```rust
fn main() {
    let x = 2;
    x = 3;               // error: cannot assign twice to immutable variable
    println!("{}", x);
}
```

The error happens at **compile time**, not runtime. Fix it with `mut`.

### 4. `mut` makes a variable mutable

```rust
fn main() {
    let mut x = 2;
    x += 3;
    println!("{}", x);   // 5
}
```

### 5. `mut` changes the value, never the type

```rust
let mut x = 12;
x = "Hello";             // error: mismatched types (E0308)
```

---

## Constants

A constant can never change. It is immutable and cannot be made `mut`.

```rust
const MAX_WORDS: i32 = 130 * 120;
```

Rules:

* **The type must be annotated.**

  ```rust
  const MAX_WORDS = 12;        // error: missing type
  const MAX_WORDS: i32 = 12;   // ok
  ```

* **The value must be known at compile time.** No runtime values.

  ```rust
  let x = 2;
  const Y: i32 = x + 2;        // error: x is a runtime value (E0435)
  ```

* **Cannot be `mut`.**

  ```rust
  const mut MAX: i32 = 12;     // error
  ```

* **Naming:** `SCREAMING_SNAKE_CASE`. A name like `max_words` compiles but gives a warning.

### `let` vs `const`

| | `let` | `const` |
|---|---|---|
| Can be `mut` | yes | never |
| Type annotation | optional | required |
| Value | any expression | compile-time only |
| Where it can be declared | inside functions only | anywhere, including outside functions |

---

## Shadowing

Declaring a new variable with the same name hides the old one for the rest of the scope.
The old value is still there, but you can no longer reach it by name.

```rust
let x = 23;
let x = 1345;    // new variable, hides the first x
```

Because it creates a **new** variable, shadowing can change the type:

```rust
fn main() {
    let x = 23;
    let x = "hello";   // ok: a different variable of a different type
}
```

### `mut` vs shadowing

| | `mut` | shadowing |
|---|---|---|
| What happens | same variable, value changes in place | new variable with the same name |
| Can change type | no | yes |
| Keyword needed | `mut` | `let` again |

---

## Scope

Scope is the part of the code where a name is valid.
A `let` variable lives from its declaration to the closing `}` of its block.

```rust
fn main() {
    let x: &str = "hello";
    {
        let x: i32 = 20;       // inner x hides outer x
        println!("{}", x);     // 20
    }                          // inner x ends here
    println!("{}", x);         // hello
}
```

### Constants and scope

* A constant can be declared **outside** functions (global). `let` variables cannot.

  ```rust
  const X: i32 = 23;
  fn main() {}
  ```

* A local constant can shadow a global one with the same name, but only inside that block.

  ```rust
  const X: i32 = 5;
  fn main() {
      const X: i32 = 24;   // ok, hides the global X inside main
  }
  ```

* Two constants with the same name **in the same scope** are an error (E0428), whether global or local.

  ```rust
  const X: i32 = 5;
  const X: i32 = 10;       // error
  ```

  ```rust
  fn main() {
      const X: i32 = 24;
      const X: i32 = 123;  // error
  }
  ```