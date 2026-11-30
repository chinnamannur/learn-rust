
fn main(){
    let s:String = String::from("hello_world");
    hello(&s);
    let t:String = s;
}

fn hello(s:&String){
    print!("{}",s);
}
