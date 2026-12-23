use std::io;
fn main(){
    let mut students_number = String::new();
    io::stdin().read_line(&mut students_number).unwrap();


    let mut puzzle_pieces = String::new();
    io::stdin().read_line(&mut puzzle_pieces).unwrap();

    let students_number: Vec<usize> = students_number
    .trim()
    .split_whitespace()
    .map(|x| x.parse::<usize>().unwrap()).collect();

    let mut puzzle_pieces: Vec<usize> = puzzle_pieces
    .trim()
    .split_whitespace()
    .map(|x| x.parse::<usize>().unwrap()).collect();

    puzzle_pieces.sort();

    let window_size = students_number[0];
    let total_puzzles = students_number[1];

    let mut diff;
    let mut result = usize::MAX;

    for i  in 0..=total_puzzles-window_size {
        diff = puzzle_pieces[i+window_size-1] - puzzle_pieces[i];
        result = diff.min(result);
    }

    println!("{}", result);
}