use std::io;
fn main(){
    let mut no_people = String::new();
    io::stdin().read_line(&mut no_people).expect("Error reading the line");
    let no_people: usize = no_people.trim().parse().unwrap();

    let mut presents_delivered = String::new();
    io::stdin().read_line(&mut presents_delivered).unwrap();

    let receivers: Vec<usize> = presents_delivered
    .trim()
    .split_whitespace()
    .map(|x| x.parse::<usize>().expect("Input numbers separted by whitespaces"))
    .collect();

    let mut givers = vec![0; no_people+1];

    for (i, &receiver) in receivers.iter().enumerate() {
        let giver = i + 1;
        givers[receiver] = giver;
    }

    let result: Vec<String> = givers[1..no_people+1]
    .iter()
    .map(|x| x.to_string())
    .collect();

    println!("{}", result.join(" "));
}