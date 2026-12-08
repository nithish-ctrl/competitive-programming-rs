use std::io;

fn main() {
    for i in 0..5 {
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let input_vec: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().expect("Not a number"))
        .collect();

    let  row;
    let  col;

    for j in 0..5 {
        if input_vec[j] == 1 {
            row = i;
            col = j;
            println!("{}", (row as i32 - 2).abs() + (col as i32 - 2).abs());
            break;
        }
    }
        
    }
    
}