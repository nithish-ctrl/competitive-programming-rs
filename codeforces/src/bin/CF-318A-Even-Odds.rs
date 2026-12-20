use std::io;
fn main() {
    let mut n_k = String::new();
    io::stdin().read_line(&mut n_k).unwrap();

    let n_k: Vec<i64> = n_k
    .trim()
    .split_whitespace()
    .map(|x| x.parse().unwrap())
    .collect();

    let n = n_k[0];
    let k = n_k[1];

    let odd_count = (n + 1) / 2;
    if k <= odd_count  {
        println!("{}", 2*k -1);
    } else {
        println!("{}", 2* (k - odd_count));
    }
}