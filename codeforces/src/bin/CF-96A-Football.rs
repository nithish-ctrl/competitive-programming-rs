use std::io;

fn main(){
    let mut player_input = String::new();
    io::stdin().read_line(&mut player_input).unwrap();

    if player_input.contains("0000000") || player_input.contains("1111111") {
        println!("YES");
    } else {
        println!("NO");
    }
}