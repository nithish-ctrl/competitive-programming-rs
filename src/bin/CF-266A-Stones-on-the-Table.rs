use std::io;

fn main(){
    let mut no_stones = String::new();
    io::stdin().read_line(&mut no_stones).expect("Error reading the input");
    let no_stones = no_stones
    .trim()
    .parse()
    .expect("Input a number");

    let mut stones = String::new();
    io::stdin().read_line(&mut stones).expect("Error reading the input");
    let stones: Vec<&str> = stones
    .trim()
    .split("")
    .collect();

    let mut count = 0;
    for idx in 1..=no_stones {
        if stones[idx] == stones[idx-1] {
            count += 1
        }
    }
    println!("{}", count);
}