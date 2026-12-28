use std::io;

fn main(){
    let mut c = String::new();

    println!("enter celsius value");
    io::stdin().read_line(& mut c).expect("cannot read the input");

    let nc: f64 = c.trim().parse().expect("invalid number");

    let f : f64 = (nc*9.0)/5.0 + 32.0;

    println!("fahrenheit from celsius: {}", f);
}
