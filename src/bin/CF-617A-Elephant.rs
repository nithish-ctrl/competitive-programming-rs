use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading input");
    let input = input.trim().parse().expect("Input numbers");

    let mut curr_coords = 0;
    let mut steps = 0;

    while curr_coords < input {
        match input - curr_coords {
            0 => break,
            1 => {
                curr_coords += 1;
                steps += 1;
            } 
            2 => {
                curr_coords += 2;
                steps += 1;
            }
            3 => {
                curr_coords += 3;
                steps += 1;
            }
            4 => {
                curr_coords += 4;
                steps += 1;
            }
            _ => {
                curr_coords += 5;
                steps += 1;
            }
    }
    }
    println!("{}", steps);
}