use std::io;

const SEC_PER_MIN: u64 = 60;
const SEC_PER_HOUR: u64 = 3600;
const SEC_PER_DAY: u64 = 86400;

fn format_duration(mut sec: u64) -> String {
    let d = sec / SEC_PER_DAY;
    sec %= SEC_PER_DAY;

    let h = sec / SEC_PER_HOUR;
    sec %= SEC_PER_HOUR;

    let m = sec / SEC_PER_MIN;
    sec %= SEC_PER_MIN;

    let s = sec;

    format!("{}:{}:{}:{}", d, h, m, s)
}

fn main() {
    let mut input = String::new();

    println!("Enter duration in seconds:");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let seconds: u64 = input.trim().parse().expect("Invalid number");

    let result = format_duration(seconds);

    println!("{}", result);
}
