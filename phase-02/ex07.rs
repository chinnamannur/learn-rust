// String vs &str

fn main(){
    let s:&str = "hello world";
    println!("{}",s);
    let s = String::from("hello");
    println!("{}",s);
    
    let mut ans = String::new();
    ans.push_str("hello");
    ans.push('!');
    println!("{}",ans);
}
