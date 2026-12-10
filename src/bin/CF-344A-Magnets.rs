use std::io;
fn main(){
    let mut no_magnets = String::new();
    io::stdin().read_line(&mut no_magnets).unwrap();

    let no_magnets: i32 = no_magnets.trim().parse().expect("Error reading input");
    let mut count = 1;
    let mut prev = ' ';
    for _ in 0..no_magnets {
        let mut curr_pole = String::new();
        io::stdin().read_line(&mut curr_pole).unwrap();

        let mut iter = curr_pole.trim().chars();
        let left = iter.next().unwrap();
        let right = iter.next().unwrap();

        if prev == left {
            count += 1;
        }
        prev = right;
    }
    println!("{}", count);
    
}