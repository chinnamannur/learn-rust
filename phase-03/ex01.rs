// Ownership rules 

// Every Value has Owner
// In Rust value can have only one owner
// if owner gets out of scope value dropped

// fixed size : copy
// They implement Copy Trait 
// Their copy is inexpensive as thier values are stored in stack 
fn main(){
    let x:i32 = 12;
    let y = x;
    print!("x:{} , y:{}",x,y);
}
