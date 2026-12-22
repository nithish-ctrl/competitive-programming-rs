use std::io;
fn main() {
    let mut program_input = String::new();
    io::stdin().read_line(&mut program_input).unwrap();

    if program_input.contains("H") || program_input.contains("Q") || program_input.contains("9") {
        println!("YES");
    } else { println!("NO"); }
}