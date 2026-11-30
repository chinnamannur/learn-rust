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

