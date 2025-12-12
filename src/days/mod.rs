mod day01;
mod day02;

pub fn run(day: u32, file_path: &str) {
    match day {
        1 => day01::solve(file_path),
        2 => day02::solve(file_path),
        _ => println!("Day {} not implemented yet", day),
    }
}
