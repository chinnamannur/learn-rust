// getting nth character
// slice of the String 

fn main(){
    let s:String = String::from("hello");
    println!("{:?}",&s[0..2]);
    println!("{}",s.chars().nth(2).unwrap_or('!'));
    
    let x = s.chars().count();
    print!("{}",x);
}
