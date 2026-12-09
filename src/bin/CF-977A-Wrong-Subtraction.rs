use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the input");

    let input: Vec<i32> = input
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Input numbers separated by whitspaces"))
    .collect();

    let mut number = input[0];
    let k = input[1];

    for _ in 1..=k {
        number = if number % 10 ==0 {number/10} else {number-1};
    }
    println!("{}", number);


}