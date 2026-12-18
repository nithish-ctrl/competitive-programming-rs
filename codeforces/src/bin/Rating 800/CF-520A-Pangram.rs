use std::{io, collections::HashSet};
fn main() {
    let mut no_chars = String::new();
    io::stdin().read_line(&mut no_chars).expect("Error reading the input");

    let mut input_string = String::new();
    io::stdin().read_line(&mut input_string).expect("Error reading the string");

    let mut all_chars: HashSet<char> = HashSet::new();

    for c in input_string.trim().chars() {
        all_chars.insert(c.to_ascii_lowercase());
    }
    
    if all_chars.len() == 26 {
        println!("YES");
    } else {
        println!("NO");
    }
}