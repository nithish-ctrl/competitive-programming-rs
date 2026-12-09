use std::io;
fn main(){
    let mut no_games = String::new();
    io::stdin().read_line(&mut no_games).expect("Error reading the input");

    let mut game_result = String::new();
    io::stdin().read_line(&mut game_result).expect("Error reading the input");

    let anton_score = game_result.chars().filter(|x| x == &'A').count();
    let danik_score = game_result.chars().filter(|x| x == &'D').count();
    if anton_score > danik_score {
        println!("Anton");
    } else if anton_score < danik_score{
        println!("Danik");
    } else {
        println!("Friendship");
    }
}