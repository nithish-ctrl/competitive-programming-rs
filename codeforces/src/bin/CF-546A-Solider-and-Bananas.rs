use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the input");

    let input: Vec<i32> = input
    .trim()
    .split_whitespace()
    .map(|x| x.parse::<i32>().expect("Input numbers"))
    .collect();

    let first_cost = input[0];
    let wallet = input[1];
    let bananas_required = input[2];
    
    let cost = first_cost * ((bananas_required)*(bananas_required + 1))/2;
    let borrow_money = if cost-wallet>0 {cost-wallet} else {0};
    
    println!("{}", borrow_money);
}