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

        for n in start..=end {
            let id: String = n.to_string();
            let len: usize = id.len();
            let half_len: usize = i32::div_euclid(len as i32, 2) as usize;

            if id[0..half_len] == id[half_len..len] {
                count += n;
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
            let id: String = n.to_string();

            for i in 1..id.len() {
                if id.len() % i != 0 {
                    continue;
                }

                let pattern = &id[0..i];
                let mut buf: String = String::new();

                while buf.len() < id.len() {
                    buf.push_str(pattern);
                }

                if buf[0..id.len()] == *id {
                    count += n;
                    break;
                }
            }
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

    #[test]
    fn test_part2() {
        let ranges = read_values("input/day02_ex.txt", ",");
        assert_eq!(part2(&ranges), 4174379265);
    }
}
