fn main() {
    let arr = ['A', 'b', 'C', 'd', '5', '8', 'x', 'Z'];

    let mut digit = 0;
    let mut upper = 0;
    let mut lower = 0;

    for i in arr.iter() {
        if i.is_uppercase() {
            upper += 1;
        } else if i.is_lowercase() {
            lower += 1;
        } else {
            digit += 1;
        }
    }

    println!("the counts are digit: {digit}, upper: {upper}, lower: {lower}");
}
