fn main() {
    let a: u8 = 3;
    let b: u8 = u8::MAX;  // or let b: u8 = 4;

    match b.checked_add(a) {
        Some(n) => println!("sum is : {n}"),
        None => println!("overflow occured"),
    }

    // this none conditions hit when we use out of range of u8 like u32 or i32 or more
    // let b = u8::MAX;
}
