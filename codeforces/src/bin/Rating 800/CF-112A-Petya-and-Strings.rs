use std::io;
fn main() {
    let mut string1 = String::new();
    io::stdin().read_line(&mut string1).expect("Failed to read line");

    let mut string2 = String::new();
    io::stdin().read_line(&mut string2).expect("Failed to read line");


    if string1.to_lowercase() < string2.to_lowercase() {
        println!("-1");
    } else if string1.to_lowercase() == string2.to_lowercase(){
        println!("0");
    } else {
        println!("1");
    }
}