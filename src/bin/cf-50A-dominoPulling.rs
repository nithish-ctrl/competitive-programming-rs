use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let dimensions: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().expect("Not a number"))
        .collect();
    let m = dimensions[0];
    let n = dimensions[1];
    println!("{}", (m * n)/2);
}