use std::io;

fn main() {
    let mut no_input_k = String::new();
    io::stdin().read_line(&mut no_input_k).expect("Failed to read line");
    let n_and_k: Vec<u32> = no_input_k
        .trim()
        .split_whitespace()
        .map(|x|x.parse().expect("Not a number"))
        .collect();

    let k = n_and_k[1];

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let input_vec: Vec<u32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().expect("Not a number"))
        .collect();

    let mut count = 0;
        
    for i in input_vec.iter().cloned() {
            if input_vec[(k-1) as usize] <= i && i>0 {
                count += 1;
            }
    
    }
    println!("{}", count);
}