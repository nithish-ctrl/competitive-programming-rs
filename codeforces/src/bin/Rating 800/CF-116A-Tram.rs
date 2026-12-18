use std::io;

fn main(){
    let mut no_stops = String::new();
    io::stdin().read_line(&mut no_stops).expect("Error readind the line");
    let no_stops = no_stops.trim().parse::<i32>().expect("Enter a valid number");
    
    let mut curr_passenger = 0;

    let mut max_passenger = 0;

    for _ in 0..no_stops {
        let mut exit_enter = String::new();
        io::stdin().read_line(&mut exit_enter).expect("Error reading the line");
        let exit_enter: Vec<i32> = exit_enter
        .trim()
        .split_whitespace()
        .map(|x| x.parse::<i32>().expect("Enter a valid number"))
        .collect();

        curr_passenger += exit_enter[1] - exit_enter[0];
        max_passenger = max_passenger.max(curr_passenger);
    }

    
    print!("{}", max_passenger);
}