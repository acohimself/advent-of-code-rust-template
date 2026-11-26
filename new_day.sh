#!/bin/bash

# Script to create a new Advent of Code day

set -euo pipefail

if [ -z "${1:-}" ]; then
    echo "Usage: ./new_day.sh <day_number>"
    echo "Example: ./new_day.sh 3"
    exit 1
fi

if ! [[ "$1" =~ ^[0-9]+$ ]]; then
    echo "Error: Day must be a number, got '$1'"
    exit 1
fi

# Force base 10 so leading zeros (e.g. 08) aren't parsed as octal
DAY=$((10#$1))

# Same rule as LAST_DAY in src/lib.rs: 25 days before 2025, 12 from 2025 onwards
YEAR=$(sed -n 's/^const YEAR: u32 = \([0-9]*\);/\1/p' src/lib.rs)
if [ -z "$YEAR" ]; then
    echo "Error: Could not read YEAR from src/lib.rs"
    exit 1
fi
if (( YEAR < 2025 )); then LAST_DAY=25; else LAST_DAY=12; fi

if (( DAY < 1 || DAY > LAST_DAY )); then
    echo "Error: Day must be between 1 and $LAST_DAY for $YEAR, got $DAY"
    exit 1
fi

DAY_PADDED=$(printf "%02d" "$DAY")
DAY_FILE="src/days/day${DAY_PADDED}.rs"

# Check if day already exists
if [ -f "$DAY_FILE" ]; then
    echo "Error: Day $DAY already exists at $DAY_FILE"
    exit 1
fi

# Create the day file
cat > "$DAY_FILE" << 'EOF'
use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(DAY_NUM);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

fn part1(input: &str) -> i64 {
    // TODO: Implement part 1
    0
}

fn part2(input: &str) -> i64 {
    // TODO: Implement part 2
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
example input here";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
EOF

# Replace DAY_NUM with the actual day number
sed -i.bak "s/DAY_NUM/$DAY/g" "$DAY_FILE" && rm "${DAY_FILE}.bak"

echo "✓ Created $DAY_FILE"

# Update src/days.rs
if ! grep -q "pub mod day${DAY_PADDED};" src/days.rs; then
    echo "pub mod day${DAY_PADDED};" >> src/days.rs
    echo "✓ Added module to src/days.rs"
else
    echo "⚠ Module already exists in src/days.rs"
fi

# Update src/main.rs
if ! grep -q "$DAY => days::day${DAY_PADDED}::solve()" src/main.rs; then
    # Insert before the "not yet implemented" fallback arm of the day match
    sed -i.bak "s/^        _ => println!(\"Day {} not yet implemented\"/        $DAY => days::day${DAY_PADDED}::solve(),\\
&/" src/main.rs && rm src/main.rs.bak
    if ! grep -q "$DAY => days::day${DAY_PADDED}::solve()" src/main.rs; then
        echo "Error: Could not add day to src/main.rs (fallback arm not found), add it manually"
        exit 1
    fi
    echo "✓ Added day to src/main.rs"
else
    echo "⚠ Day already exists in src/main.rs"
fi

echo ""
echo "Day $DAY is ready!"
echo "Run with: cargo run $DAY"
echo "Test with: cargo test day${DAY_PADDED}"
