use std::io;

fn abbreviate(word: &str) -> String {
    let len = word.len();
    if len > 10 {
        let first_char: char = word.chars().next().unwrap();
        let last_char: char = word.chars().last().unwrap();
        let middle_count: &str = &(len - 2).to_string();
        format!("{0}{1}{2}", first_char, middle_count, last_char)
    } 
    else {
    word.to_string()
    }
}
fn main() {
    let mut no_input = String::new();
    io::stdin().read_line(&mut no_input).expect("Failed to read input");
    let no_input: usize = no_input.trim().parse().expect("Please type a number!");
    for _i in 0..no_input {
        let mut word = String::new();
        io::stdin().read_line(&mut word).expect("Failed to read word");
        let result = abbreviate(&word.trim());
        println!("{}", result);
    }
}