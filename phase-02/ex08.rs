// String vs &str 

// convert &str into String use to_string()
// convert String into &str use as_str() 
// We can pass reference of String in place of &str 

fn main(){
    let t:String = String::from("hello");
    hello(&t);
    
    let x:String = String::from("hello,world");
    let y:&str = x.as_str();
    println!("{}",y);
}
fn hello(s:&str){
    println!("{}",s);
}
