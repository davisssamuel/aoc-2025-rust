use aoc_2025_rust::read_lines;

pub fn solve(file_path: &str) {
    let lines = read_lines(file_path);

    println!("Part 1: {}", part1(&lines));
    println!("Part 2: {}", part2(&lines));
}

fn part1(lines: &Vec<String>) -> i32 {
    let mut pos: i32 = 50;
    let mut count: i32 = 0;

    for line in lines {
        let clicks: i32 = line[1..line.len()].parse().expect("Not a valid number");
        let delta = if &line[0..1] == "L" { -clicks } else { clicks };

        pos = (((pos + delta) % 100) + 100) % 100;

        if pos == 0 {
            count += 1;
        }
    }

    count
}

fn part2(lines: &Vec<String>) -> i32 {
    let mut pos: i32 = 50;
    let mut count: i32 = 0;

    for line in lines {
        let clicks: i32 = line[1..line.len()].parse().expect("Not a valid number");
        let delta = if &line[0..1] == "L" { -clicks } else { clicks };

        let start = pos;
        pos = (((pos + delta) % 100) + 100) % 100;

        if pos == 0 {
            count += 1;
        } else if (delta > 0 && pos < start) || (start != 0 && delta < 0 && pos > start) {
            count += 1;
        }

        count += i32::div_euclid(clicks, 100);
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let lines = read_lines("input/day01_ex.txt");
        assert_eq!(part1(&lines), 3);
    }

    #[test]
    fn test_part2() {
        let lines = read_lines("input/day01_ex.txt");
        assert_eq!(part2(&lines), 6);
    }
}
