use std::io;
use std::collections::HashSet;

fn distinct(year: i32) -> bool {
    let year_str = year.to_string();

    let mut distinct_year: HashSet<char> = HashSet::new();
    for i in year_str.chars(){
        distinct_year.insert(i);
    }
    return distinct_year.len() == 4;

}

fn main(){
    let mut given_year = String::new();
    io::stdin().read_line(&mut given_year).expect("Error reading the line");

    let mut year_value = given_year.trim().parse::<i32>().expect("Enter a valid year") + 1; 
    while year_value <= 10000 {
        if distinct(year_value) {
            println!("{}", year_value); 
            break;
        } else {
            year_value += 1;
        }
    }
}