use std::io;

fn valid(a: i32, b: i32, c: i32) -> bool {
    let sum_of_digits = a + b + c;
    if sum_of_digits >= 2 {
        true
    } else {
        false
    }
}

fn main() {
    let mut no_input = String::new();
    io::stdin().read_line(&mut no_input).expect("Failed to read line");

    let no_input: usize = no_input.trim().parse().expect("Please type a number!");
    let mut count = 0;

    for _i in 0..no_input {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read this line");

        let nums: Vec<i32> = input
            .trim()
            .split_whitespace()
            .map(|x| x.parse().expect("Not a number"))
            .collect();

    let a = nums[0];
    let b = nums[1];
    let c = nums[2];

        if valid(a, b, c){
            count += 1;
        }

    }
    println!("{}", count);
}