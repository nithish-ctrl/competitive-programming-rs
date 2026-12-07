use std::io;

fn main(){
    println!("Enter the weight of the watermelon: ");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let w: i32 = input.trim().parse().expect("Please type a number!");
    if w % 2 == 0 && w > 2 {
        println!("YES");
    } else {
        println!("NO");
    }
}