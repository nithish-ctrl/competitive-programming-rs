use std::io;
fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the line");

    let input_vec: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse::<i32>().expect("Enter numbers"))
        .collect();

    let mut limak_weight = input_vec[0];
    let mut bob_weight = input_vec[1];
    let mut number_of_years = 0;
    
    while limak_weight <= bob_weight {
        limak_weight *= 3;
        bob_weight *= 2;
        number_of_years += 1;
    }
    println!("{}", number_of_years);
}