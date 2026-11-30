// size of types 

fn main(){
    let a = std::mem::size_of::<u8>();
    let b = std::mem::size_of::<u16>();
    let c = std::mem::size_of::<u32>();
    let d = std::mem::size_of::<u64>();
    let e = std::mem::size_of::<u128>();
    println!("u8 : {} , u16 : {} , u32 : {}, u64: {}, u128: {}",a,b,c,d,e);
    println!("u8 : {} , u16 : {} , u32 : {}, u64: {}, u128: {}",u8::MIN,u16::MIN,u32::MIN,u64::MIN,u128::MIN);
    println!("u8 : {} , u16 : {} , u32 : {}, u64: {}, u128: {}",u8::MAX,u16::MAX,u32::MAX,u64::MAX,u128::MAX);
    
    let a = std::mem::size_of::<i8>();
    let b = std::mem::size_of::<i16>();
    let c = std::mem::size_of::<i32>();
    let d = std::mem::size_of::<i64>();
    let e = std::mem::size_of::<i128>();
    println!("i8 : {} , i16 : {} , i32 : {}, i64: {}, i128: {}",a,b,c,d,e);
    println!("i8 : {} , i16 : {} , i32 : {}, i64: {}, i128: {}",i8::MIN,i16::MIN,i32::MIN,i64::MIN,i128::MIN);
    println!("i8 : {} , i16 : {} , i32 : {}, i64: {}, i128: {}",i8::MAX,i16::MAX,i32::MAX,i64::MAX,i128::MAX);
    
    
    let a = std::mem::size_of::<f32>();
    let b = std::mem::size_of::<f64>();
    println!("f32 :{}  f64:{}",a,b);
    println!("f32 :{}  f64:{}",f32::MIN,f64::MIN);
    println!("f32 :{}  f64:{}",f32::MAX,f64::MAX);
    
    let a = std::mem::size_of::<char>();
    let b = std::mem::size_of::<bool>();
    println!("char: {} , bool : {}",a,b);
}
