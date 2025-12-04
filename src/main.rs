use std::fs;
use std::env;

// This is gonna get awfully repetitious...
pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;
pub mod day10;
pub mod day11;
pub mod day12;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!("Usage: cargo run daynum filename");
        std::process::exit(2);
    }

    let day_num = &args[1];
    let filename = &args[2];
    let input = fs::read_to_string(filename)
        .unwrap_or_else(|_| panic!("{filename} not found"));

    match day_num.as_str() {
        // So is this, but it seems harder to avoid.
        "1" => day1::solve(&input),
        "2" => day2::solve(&input),
        "3" => day3::solve(&input),
        "4" => day4::solve(&input),
        "5" => day5::solve(&input),
        "6" => day6::solve(&input),
        "7" => day7::solve(&input),
        "8" => day8::solve(&input),
        "9" => day9::solve(&input),
        "10" => day10::solve(&input),
        "11" => day11::solve(&input),
        "12" => day12::solve(&input),
        _ => println!("no code for {day_num} yet")
    }
}
