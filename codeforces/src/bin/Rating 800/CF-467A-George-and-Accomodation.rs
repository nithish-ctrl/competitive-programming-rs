use std::io;
fn main(){
    let mut no_rooms = String::new();
    io::stdin().read_line(&mut no_rooms).unwrap();
    
    let no_rooms: i32 = no_rooms.trim().parse().unwrap();

    let mut counter = 0;

    for _ in 1..=no_rooms {
        let mut accomodation_details = String::new();
        io::stdin().read_line(&mut accomodation_details).unwrap();

        let mut iter = accomodation_details.trim().split_whitespace();
        let people_living = iter.next().unwrap().parse::<i32>().unwrap();
        let total_capacity = iter.next().unwrap().parse::<i32>().unwrap();

        if total_capacity - people_living >= 2 {
            counter += 1;
        } 
    }
    println!("{}", counter);
}