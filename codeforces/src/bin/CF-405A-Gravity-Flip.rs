use std::io;
fn main() {
    let mut no_column = String::new();
    io::stdin().read_line(&mut no_column).unwrap();

    let mut blocks = String::new();
    io::stdin().read_line(&mut blocks).unwrap();

    let mut blocks: Vec<i32> = blocks.trim().split_whitespace().map(|x|x.parse::<i32>().unwrap()).collect();
    blocks.sort();

    let result = blocks.iter().map(|x| x.to_string()).collect::<Vec<String>>().join(" ");

    println!("{}", result);
}