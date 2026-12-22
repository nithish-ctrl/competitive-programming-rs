use std::io;
fn main() {
    let mut remix_song = String::new();
    io::stdin().read_line(&mut remix_song).unwrap();

    let remix_song = remix_song.split("WUB");

    let original_song: String = remix_song.filter(|x| x != &"WUB").collect::<Vec<_>>().join(" ").trim().to_string();

    println!("{}", original_song);
}