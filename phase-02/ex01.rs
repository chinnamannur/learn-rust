// Data Types 

// Integer 

fn main(){
    let x:i32 = 14;
    let y:u8 = 12_u8;
    
    let x:u8 = 255;
    let y:u8 = u8::wrapping_add(x,1);
    let z:Option<u8> = u8::checked_add(x,1);
    let a:u8 = u8::saturating_add(x,1);
    
    print!("{} {:?} {}",y,z,a);
}
