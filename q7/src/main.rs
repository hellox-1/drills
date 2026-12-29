fn reverse_digits(mut n: u32) -> Option<u32> {
    let mut reversed: u32 = 0;

    while n > 0 {
        let digit = n % 10;

        reversed = reversed.checked_mul(10)?.checked_add(digit)?;

        n /= 10;
    }

    Some(reversed)
}

fn main() {
    match reverse_digits(123445){
        Some(n) => println!("reversed number is : {n}"),
        None => println!("overflow integer")
    }
}
