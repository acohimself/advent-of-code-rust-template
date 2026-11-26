# Advent of Code - Rust Template

A clean, efficient template for solving Advent of Code puzzles in Rust.

## Features

- Single binary with day selection via CLI
- Automatic input downloading from adventofcode.com
- Common utility functions for parsing
- Test-driven development support
- Automatic day generation script

## Quick Start

### 1. Use this template

Click "Use this template" on GitHub

### 2. Set up for your year

```bash
./setup.sh        # current year
./setup.sh 2025   # or a specific year
```

This updates the package name in `Cargo.toml` and the `YEAR` used for input downloads. It's safe to re-run to switch years. The library is always named `aoc`, so imports like `use aoc::read_input;` never need to change.

The year also sets how many days there are: 25 for events before 2025, 12 from 2025 onwards. `cargo run` and `new_day.sh` only accept days in that range.

### 3. Set up your session cookie (for automatic input downloads)

Get your session cookie from adventofcode.com:
1. Log into https://adventofcode.com
2. Open browser DevTools (F12)
3. Go to Application/Storage → Cookies
4. Copy the value of the `session` cookie

Set it as an environment variable:

**Bash/Zsh:**
```bash
export AOC_SESSION=your_session_cookie_here
```

**Fish:**
```fish
set -Ux AOC_SESSION your_session_cookie_here
```

The cookie expires after about a month. If downloads start failing with `HTTP 500` or `HTTP 400`, copy a fresh one from your browser.

### 4. Create a new day

Day 1 is already included in `src/days/day01.rs`. Add the following days with:

```bash
./new_day.sh 2
```

This will:
- Create `src/days/day02.rs` with the template
- Update `src/days.rs` to include the module
- Update `src/main.rs` to add the day to the runner

### 5. Implement your solution

Edit `src/days/dayXX.rs`:
- Add example input to `EXAMPLE` constant
- Update test expectations
- Implement `part1()` and `part2()`

When you run your solution, the input will be automatically downloaded if not present!

### 6. Test and run

```bash
# Run tests
cargo test day01 -- --nocapture

# Run actual solution
cargo run 1

# Run with full optimisations
cargo run --release 1
```

Dev builds are already lightly optimised (`opt-level = 1` in `Cargo.toml`), which is roughly 10x faster than Rust's default and keeps overflow checks, so an overflowing answer panics instead of silently wrapping. Use `--release` when a brute-force solution needs every bit of speed; it's about 2x faster again, but without overflow checks.

## Utility Functions

Available in `src/lib.rs`:

```rust
// Read input file as string (auto-downloads if missing)
let input = read_input(1);

// Parse lines into numbers
let numbers: Vec<i32> = parse_numbers(&input);

// Split by blank lines (for grouped inputs)
let groups = split_by_blank_lines(&input);

// Run a closure and get its result plus how long it took (used in each day's solve())
let (answer, time) = measure(|| part1(&input));
```

### Grid

`src/grid.rs` has a `Grid<T>` for the many map/maze puzzles. Coordinates are `(x, y)` with `(0, 0)` top-left.

```rust
use crate::Grid;

let grid = Grid::parse(&input);                 // Grid<char>, one row per line
let nums: Grid<i64> = Grid::parse_tokens(&input); // whitespace-separated values

grid.get(x, y);                // Option<&T>, None outside the grid
grid.set(x, y, '#');           // panics outside the grid
grid.find(&'S');               // Option<(x, y)> of the first match
grid.iter();                   // ((x, y), &value) for every cell
grid.neighbors4(x, y);         // up/right/down/left values inside the grid
grid.neighbors8_indices(x, y); // positions of all 8 surrounding cells
grid.row(y); grid.col(x); grid.transpose();
println!("{grid}");            // print a Grid<char> while debugging
```

## Project Structure

```
.
├── Cargo.toml          # Project configuration
├── Cargo.lock          # Exact dependency versions
├── setup.sh            # Script to set the year
├── new_day.sh          # Script to generate new days
├── src/
│   ├── lib.rs          # Utility functions
│   ├── grid.rs         # Grid<T> helper
│   ├── main.rs         # CLI runner
│   ├── days.rs         # Module declarations
│   └── days/
│       └── day01.rs    # Day 1 solution
└── input/
    └── day01.txt       # Puzzle input (gitignored)
```

