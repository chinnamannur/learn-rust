# Ownership

* Ownership is the rules of Rust to provide memory safety

## Rules of Ownership

* Every Variable has owner in rust
* Every value can have only one owner
* When owner goes out of scope the value gets dropped


# Stack and Heap

## Stack
* Stack is the memory in which Last In First Out principle
* In the stack fixed size variables are stored
* The allocation is very fast because the element are going to top of stack
* The Accessing value is faster compare to those of unfixed size

## Heap
* Heap is the memory in which unfixed size variables are stored
* The allocation is slow as the memory identifier wants to find the memory
* The pointer is stored in stack while value is in heap
* pointer is the one which holds the address where the value was stored

* When accessing it access pointer from stack and pointer contains memory location
* From there value was found so accessing is slower

## Values implements Copy Trait : most fixed size types
They tend to copy from stack 

## Values in heap tends to move the ownership 


```rust

fn main(){
    let x:String = String::from("hello");
    let y:String = x;
    println!("{}",x);
}
```
```txt
Compiling playground v0.0.1 (/playground)
error[E0382]: borrow of moved value: `x`
 --> src/main.rs:5:19
  |
3 |     let x:String = String::from("hello");
  |         - move occurs because `x` has type `String`, which does not implement the `Copy` trait
4 |     let y:String = x;
  |                    - value moved here
5 |     println!("{}",x);
  |                   ^ value borrowed here after move
```


# here 
```rust

fn main(){
    let x:i32 = 12;
    do_some_thing(x);
    println!("{}",x);
}
fn do_some_thing(x:i32){
    println!("{}",x);
}
```
Just copied 


```rust

fn main(){
    let s:String = String::from("hello");
    do_some_thing(s);
    println!("{}",s);
}
fn do_some_thing(x:String){
    println!("{}",x);
}
```

fix :
```txt
Standard Error
   Compiling playground v0.0.1 (/playground)
error[E0382]: borrow of moved value: `s`
 --> src/main.rs:5:19
  |
3 |     let s:String = String::from("hello");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
4 |     do_some_thing(s);
  |                   - value moved here
5 |     println!("{}",s);
  |                   ^ value borrowed here after move
```




```rust
// Borrowing 
// Borrowing rules :
// We can borrow either one mutable or any number of immutable references at time
// Reference has to be valid
// Borrowing mutable ones requires owner to be mutable
fn main(){
    let mut s:String = String::from("hello");
    do_some_thing(&s);
    println!("{}",s);
    let x = &mut s;
    x.push_str("world");
    println!("{}",x);
}
fn do_some_thing(x:&String){
    println!("{}",x);
}
```


```rust
// Borrowing 
// Borrowing rules :
// We can borrow either one mutable or any number of immutable references at time
// Reference has to be valid
// Borrowing mutable ones requires owner to be mutable
fn main(){
    let mut s:String = String::from("hello");
    let x = &s;
    let y = &s;
    print!("{} {} ",x,y);
    let z = &mut s;
    println!("{}",x);
}

```
Wer cannot borrow mutable when there is another references used after wards we should gets only after ensure anywhere else after this code
