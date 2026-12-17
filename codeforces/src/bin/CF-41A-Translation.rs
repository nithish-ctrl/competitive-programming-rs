use std::io;
fn main() {
    let mut berlandish = String::new();
    io::stdin().read_line(&mut berlandish).expect("Error reading the input");

    let mut birlandish = String::new();
    io::stdin().read_line(&mut birlandish).expect("Error reading the input");

    let reversed_berlandish =  berlandish.chars().rev().collect::<String>();

    if reversed_berlandish.trim() == birlandish.trim() {
        println!("YES");
    } else {
        println!("NO");
    }
}