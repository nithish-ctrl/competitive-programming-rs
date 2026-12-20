use std::io;
fn main() {
    let mut no_coins = String::new();
    io::stdin().read_line(&mut no_coins).unwrap();

    let mut coins = String::new();
    io::stdin().read_line(&mut coins).unwrap();

    let mut coins: Vec<usize> = coins
    .trim()
    .split_whitespace()
    .map(|x| x.parse::<usize>().unwrap())
    .collect();

    let mut  coins_sum: usize = coins.iter().sum();
    coins_sum = coins_sum / 2;

    coins.sort();
    coins.reverse();

    let mut sum = 0;
    let mut count = 0;

    for coin_value in coins {
        sum += coin_value;
        count += 1;

        if sum > coins_sum {
            println!("{}", count);
            break;
        }
        
    }

}