use std::{collections::HashSet, io};
fn main() {
    /* 
    let mut total_levels = String::new();
    io::stdin().read_line(&mut total_levels).expect("Error reading the message");

    let total_levels = total_levels.trim().parse::<usize>().unwrap();

    let mut x_levels = String::new();
    io::stdin().read_line(&mut x_levels).expect("Error reading the message");

    let x_levels: Vec<i32>= x_levels.trim().split_whitespace().map(|x| x.parse::<i32>().unwrap()).collect();

    let mut y_levels = String::new();
    io::stdin().read_line(&mut y_levels).expect("Error reading the message");

    let y_levels: Vec<i32>= y_levels.trim().split_whitespace().map(|x| x.parse::<i32>().unwrap()).collect();

    let mut levels_passed: HashSet<i32> = HashSet::new();
    
    for level in x_levels.iter().skip(1) {
        levels_passed.insert(*level);
    }

    for level in y_levels.iter().skip(1) {
        levels_passed.insert(*level);
    }

    if levels_passed.len() == total_levels {
        println!("I become the guy.");
    } else {
        println!("Oh, my keyboard!");
    }
    */ 

    // Optimised Code 
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let total_levels: usize = input.trim().parse().unwrap();

    let mut levels_passed:HashSet<usize> = HashSet::with_capacity(total_levels); 

    for _ in 0..2 {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();

        levels_passed.extend(
            input.trim().split_whitespace().skip(1).map(|x| x.parse::<usize>().unwrap())
        );
    }

    if levels_passed.len() == total_levels {
        println!("I become the guy.");
    } else {
        println!("Oh, my keyboard!");
    }

}