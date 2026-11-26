#!/bin/bash

# Script to set up the template for a specific year.
# Safe to re-run, e.g. to switch the repo to a new year.

set -euo pipefail

# Default to the current year if none is given
YEAR=${1:-$(date +%Y)}

if ! [[ "$YEAR" =~ ^20[0-9]{2}$ ]]; then
    echo "Usage: ./setup.sh [year]"
    echo "Example: ./setup.sh 2025   (defaults to the current year)"
    exit 1
fi

echo "Setting up Advent of Code template for year $YEAR..."

# Update package name in Cargo.toml (matches both the original and a previous year's name)
sed -i.bak -E "s/^name = \"advent-of-code(-[0-9]+)?\"$/name = \"advent-of-code-$YEAR\"/" Cargo.toml && rm Cargo.toml.bak
echo "✓ Updated Cargo.toml"

# Update src/lib.rs
sed -i.bak "s/const YEAR: u32 = [0-9]*;/const YEAR: u32 = $YEAR;/" src/lib.rs && rm src/lib.rs.bak
echo "✓ Updated src/lib.rs"

echo ""
echo "Setup complete! Your template is now configured for Advent of Code $YEAR."
echo ""
echo "Next steps:"
echo "1. Set your session cookie:"
echo "   Bash/Zsh: export AOC_SESSION=your_session_cookie_here"
echo "   Fish:     set -Ux AOC_SESSION your_session_cookie_here"
echo "2. Day 1 is ready in src/days/day01.rs, run it with: cargo run 1"
echo "3. Add the next days with: ./new_day.sh 2"
