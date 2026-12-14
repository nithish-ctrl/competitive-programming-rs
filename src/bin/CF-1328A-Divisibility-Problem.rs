use std::io;

fn divisibility_check(input1: i64, input2: i64) -> bool {
    if input1 % input2 == 0 {
        return true
    } 
    return false 
}

fn main() {
    let mut no_input = String::new();
    io::stdin().read_line(&mut no_input).unwrap();

    let no_input = no_input.trim().parse().expect("Input number");

    for _ in 1..=no_input {

        let mut inputs = String::new();
        io::stdin().read_line(&mut inputs).unwrap();

        let inputs: Vec<i64> = inputs.trim().split_whitespace().map(|a| a.parse::<i64>().unwrap()).collect();

        let input1 =  inputs[0]; 
        let  input2: i64 = inputs[1];

        if divisibility_check(input1, input2) {
            println!("0");
        } else {
            println!("{}", input2 - (input1 % input2));
        }
    }
}