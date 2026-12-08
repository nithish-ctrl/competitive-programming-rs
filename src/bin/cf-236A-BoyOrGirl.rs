use std::io;
use std::collections::HashSet;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let mut set: HashSet<char> = HashSet::new();
    for c in input.trim().chars() {
        set.insert(c);
    }
    let len_hash = set.len();
    if len_hash % 2 == 0 {
        println!("CHAT WITH HER!");
    } else {
        println!("IGNORE HIM!");
    }
}