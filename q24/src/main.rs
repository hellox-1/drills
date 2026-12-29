fn main() {
    let number = 10;
    let mut temp = 1;
    loop {
        if temp > number {
            println!("number is {temp}");
            return;
        }
        temp *= 2;
    }
}
