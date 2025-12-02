use std::fs;
use std::env;

// This is gonna get awfully repetitious...
pub mod day1;
pub mod day2;
pub mod day3;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day_num = &args[1];
    let filename = &args[2];
    let input = fs::read_to_string(filename)
        .unwrap_or_else(|_| panic!("{filename} not found"));

    match day_num.as_str() {
        // So is this, but it seems harder to avoid.
        "1" => day1::solve(&input),
        "2" => day2::solve(&input),
        "3" => day3::solve(&input),
        _ => println!("no code for {day_num} yet")
    }
}
