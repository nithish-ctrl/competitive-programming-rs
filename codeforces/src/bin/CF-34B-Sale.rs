use std::{i32::{MAX}, io};
fn main(){
    let mut no_tv = String::new();
    io::stdin().read_line(&mut no_tv).unwrap();

    let no_tv: Vec<usize> = no_tv.trim().split_whitespace().map(|x| x.parse().unwrap()).collect();

    //let total_tv = no_tv[0];
    let bob_max: usize = no_tv[1];

    let mut prices = String::new();
    io::stdin().read_line(&mut prices).unwrap();

    let mut prices: Vec<i32> = prices.trim().split_whitespace().map(|x| x.parse().unwrap()).collect();
    prices.sort();

    let mut profit: i32 = 0;
    let mut max_profit = 0;

    for idx in 0..bob_max {
        if prices[idx] < 0 {
        profit -= prices[idx];
        max_profit = profit.max(max_profit);
    }
    }

    println!("{}", max_profit);
 }