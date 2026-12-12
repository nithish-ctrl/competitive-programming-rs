use std::{io, collections::HashSet};
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the input");

    let colors: HashSet<u32> = input
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Enter numbers separated by whitespaces"))
    .collect();

    let result = 4 - colors.len();
    println!("{}", result);
}