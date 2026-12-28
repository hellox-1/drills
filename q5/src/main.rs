fn swap(input: (i32, String))->(String, i32){
    let (x,y) = input;
    (y,x)
}


fn main(){
    let tup= (32, String::from("hellox-1"));

    println!("swapped values are: {:?}", swap(tup));
}
