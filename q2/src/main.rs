fn add(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for n in arr {
        sum += n
    }
    sum
}

fn min(arr: &[i32]) -> i32 {
    let mut min: i32 = arr[0];
    for i in arr.iter() {
        if i < &min {
            min = *i
        }
    }
    min
}

fn max(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    for i in arr.iter() {
        if i > &max {
            max = *i
        }
    }
    max
}

fn main() {
    let arr = [5, 12, 3, 89, 21, 7, 45, 2, 30, 16];

    println!("the sum off arr: {}", add(&arr));
    println!("the min is : {}", min(&arr));

    println!("the max is : {}", max(&arr));
}
