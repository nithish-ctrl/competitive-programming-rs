use std::io::{self, Read};
fn main(){
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();  
    //Read to string method enables us tp read as many line as we want till the EOF shortcut is received, which will be in cp websites.
    // For local testing we have to give ctrl + z before entering for the last line. I wanted to avoid taking two input from command line.

    let mut lines_all = input.lines();
    let no_juices: f32 = lines_all.next().unwrap().parse().unwrap();

    let volume_fraction: Vec<f32> = lines_all.next()
    .unwrap()
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Input valid numbers"))
    .collect();

    let orange_vol_fraction: f32 = volume_fraction.iter().sum::<f32>() / no_juices;
    println!("{}", orange_vol_fraction);
}