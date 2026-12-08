use std::io;

fn main() {
    let mut no_lines = String::new();
    io::stdin().read_line(&mut no_lines).expect("Failed to read line");
    let no_lines: usize = no_lines.trim().parse().expect("Please type a number!");
    
    let mut x = 0;

    for _ in 0..no_lines {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        
        if input.contains("++X") || input.contains("X++") {
            x += 1;
        }
        else {
            x -= 1;
        }
    }
    println!("{}", x);
}