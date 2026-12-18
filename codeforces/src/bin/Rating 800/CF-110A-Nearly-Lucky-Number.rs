use std::io;
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading input");
    
    let count = input.chars().filter(|x| x== &'4' || x== &'7').count();
    if count == 4 || count == 7 {
        println!("YES");
    } else {
        print!("NO");
    }
}