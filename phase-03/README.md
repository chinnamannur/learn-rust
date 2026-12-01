# Phase 03: Ownership and Borrowing

Ownership is the set of rules Rust uses to manage memory safely, with no garbage collector.

## Rules of ownership

* Every value has an **owner** (a variable).
* A value has only **one owner** at a time.
* When the owner goes out of scope, the value is **dropped** (its memory is freed).

---

## Stack and heap

### Stack
* Last-in, first-out.
* Holds values whose size is known at compile time.
* Allocation is very fast, because it only moves the top of the stack.
* Access is fast.

### Heap
* Holds values whose size is not known at compile time or can change.
* Allocation is slower, because the allocator has to find a free block.
* You keep a **pointer** to the value on the stack, and the value itself lives on the heap.
* Access goes through the pointer, so it takes one extra step.

A `String` is split across both:

* **Stack:** pointer, length, capacity (24 bytes on a 64-bit machine).
* **Heap:** the actual characters.

---

## Copy vs move

### Copy types
Simple types that are cheap to duplicate implement the `Copy` trait. Assigning them **copies** the value, and both variables stay usable.

Copy types include integers, floats, `bool`, `char`, `&T` (shared references), and tuples or arrays made only of Copy types.

```rust
fn main() {
    let x: i32 = 12;
    let y = x;
    println!("{} {}", x, y);   // ok: both are valid
}
```

"Fixed size" does not mean `Copy`. `&mut T` and `[String; 3]` have a fixed size but are **not** Copy.

### Move types
Types that own heap data, like `String`, `Vec` and `Box`, are **moved**. The stack part (pointer, length, capacity) is copied to the new variable and the old variable becomes invalid. The heap data is not copied, which is how Rust avoids freeing it twice.

```rust
fn main() {
    let x: String = String::from("hello");
    let y: String = x;         // x is moved into y
    println!("{}", x);         // error E0382
}
```

```txt
error[E0382]: borrow of moved value: `x`
  |     let y: String = x;
  |                     - value moved here
  |     println!("{}", x);
  |                    ^ value borrowed here after move
```

The message says "borrow" because `println!` borrows `x`, and `x` was already moved.

To keep both variables, use `.clone()`, which makes a real copy of the heap data:

```rust
let y = x.clone();
```

---

## Ownership and functions

Passing a value to a function works like assignment: Copy types are copied, other types are **moved** into the function.

```rust
fn main() {
    let x: i32 = 12;
    do_some_thing(x);
    println!("{}", x);         // ok: i32 was copied
}
fn do_some_thing(x: i32) {
    println!("{}", x);
}
```

```rust
fn main() {
    let s: String = String::from("hello");
    do_some_thing(s);          // s moved into the function
    println!("{}", s);         // error E0382
}
fn do_some_thing(x: String) {
    println!("{}", x);
}   // x is dropped here
```

Three ways to fix it:

* **Borrow:** pass `&s` instead (see below). This is usually the right choice.
* **Clone:** pass `s.clone()`.
* **Return it:** have the function return the `String` back.

---

## Borrowing

A reference lets you use a value **without taking ownership**. `&T` is a shared (read-only) reference. `&mut T` is a mutable reference.

### Borrowing rules

* At any time you can have **either** any number of `&T` **or** exactly one `&mut T`, never both.
* A reference must always be valid (it can't outlive the value).
* To take a `&mut`, the owner must be declared `mut`.

### Example that compiles

```rust
fn main() {
    let mut s: String = String::from("hello");
    do_some_thing(&s);         // shared borrow, ends when the call returns
    println!("{}", s);
    let x = &mut s;            // mutable borrow
    x.push_str("world");
    println!("{}", x);         // helloworld
}
fn do_some_thing(x: &String) {
    println!("{}", x);
}
```

A borrow also ends **before a move** if you stop using the reference:

```rust
let s = String::from("hello_world");
hello(&s);                     // borrow ends here
let t = s;                     // ok: move after the borrow is over
```

### A reference lives until its last use

A borrow lasts until the reference is **last used**, not until the end of the block.

```rust
fn main() {
    let mut s = String::from("hello");
    let x = &s;
    let y = &s;
    print!("{} {} ", x, y);
    let z = &mut s;            // &mut while x is still used below
    println!("{}", x);         // error E0502
}
```

You can't create the `&mut` while `x` is still going to be used afterwards. Fix: finish using `x` and `y` first.

```rust
let x = &s;
let y = &s;
print!("{} {} ", x, y);        // last use of x and y
let z = &mut s;                // ok now
z.push_str("!");
```

### Other borrowing errors

```rust
let a = &mut s;
let b = &mut s;                // error E0499: two mutable borrows at once
a.push('x');
```

```rust
let s = String::from("hi");
let r = &mut s;                // error E0596: s is not declared mut
```

### Tip: prefer `&str` in function parameters

A function that takes `&str` accepts both string literals and `&String`:

```rust
fn hello(s: &str) { println!("{}", s); }
```