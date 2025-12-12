mod days;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run <day> [input_file]");
        println!("Example: cargo run 1");
        println!("Example: cargo run 1 inputs/day01_ex.txt");
        return;
    }

    let day: u32 = args[1].parse().expect("Day must be a number");

    // Default to input/dayXX.txt if no input_file is specified
    let file_path = if args.len() >= 3 {
        args[2].clone()
    } else {
        format!("input/day{:02}.txt", day)
    };

    days::run(day, &file_path);
}
