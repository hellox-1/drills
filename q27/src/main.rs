fn main(){
    let score = 83;
    let grade = if (90..=100).contains(&score){
        "A"
    }else if(80..=89).contains(&score){
        "B"
    }else if (70..=79).contains(&score) {
        "C"
    }else if (60..=69).contains(&score) {
        "D"
    }else {
        "F"
    };

    println!("Score is : {score}");

    println!("Grade is : {grade}");
}
