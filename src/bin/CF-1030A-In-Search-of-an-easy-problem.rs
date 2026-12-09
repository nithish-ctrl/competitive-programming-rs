use std::io;
fn main(){
    let mut no_people = String::new();
    io::stdin().read_line(&mut no_people).expect("Error reading the line");

    let mut votes = String::new();
    io::stdin().read_line(&mut votes).expect("Error reading the line");

    let votes: Vec<i32> = votes
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Enter a number"))
    .collect();

    let hard_votes = votes.iter().filter(|x| x == &&1).count();
    if hard_votes >= 1 {
        println!("HARD");
    } else {
        println!("EASY");
    }
}