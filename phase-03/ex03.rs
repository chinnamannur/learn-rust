// The code throws error because s was borrowed out of value 
fn main(){
    let s:String = String::from("hello");
    let s1 = s;
    print!("{} {}",s,s1);
}
