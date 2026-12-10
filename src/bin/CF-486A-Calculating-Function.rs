use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let input = input.trim().parse().unwrap();

    let mut result = 0;

    let mut iter = 1;
    
    while iter <= input {
        if iter % 2 == 0 {
            result += iter;
        } else {
            result -= iter;
        }
        iter += 1;
    }
    println!("{}", result);
}