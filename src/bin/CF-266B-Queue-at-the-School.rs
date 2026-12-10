use std::io;
fn main(){
    let mut no_people_and_time = String::new();
    io::stdin().read_line(&mut no_people_and_time).expect("Error reading the line");

    let mut people_queue = String::new();
    io::stdin().read_line(&mut people_queue).expect("Error reading the line");

    // Actually we can take inputs together as lines using unwrap, then use .lines() and .next().unwrap() to extract each line. 
    /*
    Also we dont have to convert the first line to a vector to extract the values, we can use .split_whitespace() on the string and use iter to access the two element. 
    let mut iter = no_people_time.split_whitespace();
    let no_people = iter.next().unwrap().parse().unwrap();
    let time = iter.next().unwrap().parse().unwrap();
     */

    let no_people_and_time: Vec<usize> = no_people_and_time
    .trim()
    .split_whitespace()
    .map(|x| x.parse().expect("Error reading the data"))
    .collect(); 

    let mut people_queue: Vec<char> = people_queue
    .trim()
    .chars()
    .collect();

    let no_people = no_people_and_time[0];
    let time = no_people_and_time[1];

    for _ in 0..time {
    let mut idx = 1;
    while idx < no_people {    // Tried to use for loop with mutable idx and tried changing it but apparenly the change takes place only locally and does not change the iter. 
        if people_queue[idx-1] == 'B' && people_queue[idx] == 'G' {
            people_queue.swap(idx-1, idx);
            idx += 2;
        } else {
            idx += 1;
        }
    }
}
    let result_string: String = people_queue.iter().collect();
    println!("{}", result_string);
}