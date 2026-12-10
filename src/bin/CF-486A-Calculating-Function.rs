use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the value");

    let input:i64 = input.trim().parse().expect("Error reading the value");

    let result = if input % 2==0 {input/2} else {-(input+1)/2};
    println!("{}", result);
}