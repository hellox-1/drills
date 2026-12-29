fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }

    a
}

fn lcm(a: u32, b: u32) -> u32 {
    if a == 0 || b == 0 {
        return 0;
    }

    (a / gcd(a, b)) * b
}

fn main() {
    let a = 12;
    let b = 18;

    println!("GCD: {}", gcd(a, b));
    println!("LCM: {}", lcm(a, b));
}
