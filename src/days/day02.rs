use aoc_2025_rust::read_values;

pub fn solve(file_path: &str) {
    let ranges = read_values(file_path, ",");

    println!("Part 1: {}", part1(&ranges));
    println!("Part 2: {}", part2(&ranges));
}

fn part1(ranges: &Vec<String>) -> i64 {
    let mut count: i64 = 0;

    for range in ranges {
        let ids: Vec<&str> = range.split("-").collect();
        let start: i64 = ids[0].parse().expect("Not a valid number");
        let end: i64 = ids[1].parse().expect("Not a valid number");

        for i in start..=end {
            let id: String = i.to_string();
            let len: usize = id.len();
            let half_len: usize = i32::div_euclid(len as i32, 2) as usize;

            if id[0..half_len] == id[half_len..len] {
                count += i;
            }
        }
    }

    count
}

fn part2(ranges: &Vec<String>) -> i64 {
    let mut count: i64 = 0;

    for range in ranges {
        let ids: Vec<&str> = range.split("-").collect();
        let start: i64 = ids[0].parse().expect("Not a valid number");
        let end: i64 = ids[1].parse().expect("Not a valid number");

        for n in start..=end {
            if n % 2 != 0 {
                continue;
            };

            // let id: String = n.to_string();
            // let len: usize = id.len();

            // let mut str_buffer: String = String::from("");

            // for (_, c) in id.chars().enumerate() {
            //     str_buffer.push(c);
            //     let first_char: char = str_buffer
            //         .chars()
            //         .next()
            //         .expect("String should not be empty");
            //     if c == first_char && str_buffer == id[0..str_buffer.len()] {}
            // }

            // if id[0..half_len] == id[half_len..len] {
            //     count += i;
            // }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let ranges = read_values("input/day02_ex.txt", ",");
        assert_eq!(part1(&ranges), 1227775554);
    }

    // #[test]
    // fn test_part2() {
    //     let lines = read_values("input/day01_ex.txt", ",");
    //     assert_eq!(part2(&lines), 6);
    // }
}
