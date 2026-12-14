use std::io;

fn compare(input1: &Vec<char>, input2: &Vec<char>, index: usize) -> bool {
    if input1[index] == input2[index] {
        true 
    } else {
        false
    }
}

fn main() {
    let mut input1 = String::new();
    io::stdin().read_line(&mut input1).unwrap();

    let input1: Vec<char> = input1
    .trim()
    .chars()
    .collect();

    let mut input2 = String::new();
    io::stdin().read_line(&mut input2).unwrap();

    
    let input2 : Vec<char> = input2
    .trim()
    .chars()
    .collect();


    let mut result = String::new();

    let length = input2.len();
    
    for i in 0..length {
        if compare(&input1, &input2, i) {
            result.push('0');
        } else {
            result.push('1');
        }
    }
    println!("{}", result);
}