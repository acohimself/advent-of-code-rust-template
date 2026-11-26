pub mod days;
pub mod grid;

pub use grid::Grid;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const YEAR: u32 = 2024;

/// Number of puzzles in the event: 25 before 2025, 12 from 2025 onwards
pub const LAST_DAY: u8 = if YEAR < 2025 { 25 } else { 12 };

/// Download input for a given day from adventofcode.com
/// Requires AOC_SESSION environment variable to be set with your session cookie
fn download_input(day: u8) -> Result<String, Box<dyn std::error::Error>> {
    let session = std::env::var("AOC_SESSION")
        .map_err(|_| "AOC_SESSION environment variable not set")?;

    let url = format!("https://adventofcode.com/{}/day/{}/input", YEAR, day);

    // ureq returns an error for non-2xx responses, e.g. 400 (bad session) or 404 (not released yet)
    let mut response = ureq::get(&url)
        .header("Cookie", &format!("session={}", session))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(code) => format!("HTTP {}", code),
            other => other.to_string(),
        })?;

    let input = response.body_mut().read_to_string()?;

    // Create input directory if it doesn't exist
    fs::create_dir_all("input")?;

    // Save to file
    let path = format!("input/day{:02}.txt", day);
    fs::write(&path, &input)?;

    println!("✓ Downloaded input for day {} to {}", day, path);

    Ok(input)
}

/// Read input file for a given day and return as a single string
/// If the file doesn't exist, attempts to download it from adventofcode.com
///
/// Trailing newlines are removed, so the input matches `EXAMPLE` strings in tests
/// (AoC inputs end with "\n", pasted examples usually don't)
pub fn read_input(day: u8) -> String {
    let path = format!("input/day{:02}.txt", day);

    let input = if Path::new(&path).exists() {
        fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("Failed to read input file: {}", path))
    } else {
        println!("Input file not found, attempting to download...");
        match download_input(day) {
            Ok(input) => input,
            Err(e) => panic!("Failed to download input for day {}: {}\n\nMake sure:\n1. AOC_SESSION environment variable is set\n2. Your session cookie hasn't expired (they last about a month)\n3. The puzzle for day {} has been released", day, e, day),
        }
    };

    input.trim_end_matches(['\n', '\r']).to_string()
}

/// Parse a string into a vector of numbers, one per line
///
/// # Example
/// ```
/// # use aoc::parse_numbers;
/// let input = "1\n2\n3";
/// let numbers: Vec<i32> = parse_numbers(input);
/// assert_eq!(numbers, vec![1, 2, 3]);
/// ```
pub fn parse_numbers<T>(input: &str) -> Vec<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Debug,
{
    input.lines().map(|line| line.parse().unwrap()).collect()
}

/// Split a string by blank lines (double newlines) into groups
///
/// Useful for puzzles where input is separated into groups
pub fn split_by_blank_lines(input: &str) -> Vec<String> {
    input.split("\n\n").map(|s| s.to_string()).collect()
}

/// Run `f` and return its result together with how long it took
///
/// # Example
/// ```
/// # use aoc::measure;
/// let (answer, time) = measure(|| 6 * 7);
/// assert_eq!(answer, 42);
/// println!("Answer: {answer} ({time:?})");
/// ```
pub fn measure<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}
