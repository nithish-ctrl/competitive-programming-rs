use std::io;
fn main() {
    let mut no_friend_and_height = String::new();
    io::stdin().read_line(&mut no_friend_and_height).expect("Error reading the input");

    let mut friends_height = String::new();
    io::stdin().read_line(&mut friends_height).expect("Error reading the input"); 

    let no_friend_and_height : Vec<i32> = no_friend_and_height
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Enter numbers separated by whitespaces"))
    .collect();

    let friends_height: Vec<i32> = friends_height
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Enter numbers separted by whitespaces"))
    .collect();

    let fence_height = no_friend_and_height[1];

    let mut width = 0;

    for height in friends_height {
        if height > fence_height {width += 2;}
        else {width += 1;}
    }

    println!("{}", width);
}