use std::io;

fn capitilize(input_string: String) -> String {
    let mut chars = input_string.chars();
    match chars.next() {
        None => String::new(),
        Some(first_char) => first_char.to_uppercase().collect::<String>() + chars.as_str(), // ::<String> syntas is the turbofish basically to help collect() or parse() to understand the type because there could be more than one possibliity
    }
}
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading the line");

    println!("{}", capitilize(input));

}