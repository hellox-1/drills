fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn double(x: i32) -> i32 {
    x * 2
}

fn square(x: i32) -> i32 {
    x * x
}

fn main() {
    let result1 = apply(double, 5);
    let result2 = apply(square, 5);

    println!("Double: {}", result1);
    println!("Square: {}", result2);
}
