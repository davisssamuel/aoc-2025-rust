use std::fs;

/// Read entire file into a string
pub fn read_input(file_path: &str) -> String {
    fs::read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Failed to read input file: {}", file_path))
}

/// Read file and return Vec<String> of lines
pub fn read_lines(file_path: &str) -> Vec<String> {
    read_input(file_path)
        .lines()
        .map(|s| s.to_string())
        .collect()
}

/// Read file and split contents by a delimiter
pub fn read_values(file_path: &str, delimiter: &str) -> Vec<String> {
    read_input(file_path)
        .split(delimiter)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
