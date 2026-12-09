use std::io;
fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the input");
    let s = input.trim();

    let upper_count = s.chars().filter(|c| c.is_ascii_uppercase()).count(); 
    let lower_count = s.chars().filter(|c| c.is_ascii_lowercase()).count();

    if lower_count >= upper_count {
        println!("{}", s.to_lowercase());
    } else {
        println!("{}", s.to_uppercase());
    }
}