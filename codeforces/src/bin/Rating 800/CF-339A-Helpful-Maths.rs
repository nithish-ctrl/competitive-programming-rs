use std::io;
fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let mut numbers: Vec<&str> = input
        .trim()
        .split("+")
        .collect();

    numbers.sort();
 
    let result:String = numbers.join("+");
    println!("{}", result);
}