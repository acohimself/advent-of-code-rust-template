//! A 2D grid stored in one flat `Vec`, indexed by `(x, y)` with `(0, 0)` in the top-left corner.
//!
//! # Example
//! ```
//! use aoc::Grid;
//!
//! let grid = Grid::parse("S.#\n..#");
//! let start = grid.find(&'S').unwrap();
//! let open = grid.neighbors4(start.0, start.1).filter(|&&c| c == '.').count();
//! assert_eq!(open, 2);
//! ```

use std::fmt;
use std::str::FromStr;

/// Up, right, down, left
const OFFSETS4: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// All 8 surrounding cells, row by row
const OFFSETS8: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    data: Vec<T>,
}

impl Grid<char> {
    /// Parse a grid of chars, one row per line. Panics if rows have different lengths.
    pub fn parse(input: &str) -> Self {
        Self::from_rows(input.lines().map(|line| line.chars()))
    }
}

impl<T: FromStr> Grid<T>
where
    T::Err: fmt::Debug,
{
    /// Parse a grid of whitespace-separated values, e.g. numbers.
    /// Panics if a value fails to parse or rows have different lengths.
    pub fn parse_tokens(input: &str) -> Self {
        Self::from_rows(
            input
                .lines()
                .map(|line| line.split_whitespace().map(|s| s.parse::<T>().unwrap())),
        )
    }
}

impl<T: Clone> Grid<T> {
    /// Swap rows and columns
    pub fn transpose(&self) -> Self {
        Self::from_rows((0..self.width).map(|x| self.col(x).cloned()))
    }
}

impl<T> Grid<T> {
    fn from_rows<R: IntoIterator<Item = T>>(rows: impl IntoIterator<Item = R>) -> Self {
        let mut data = Vec::new();
        let mut width = 0;
        let mut height = 0;

        for row in rows {
            let before = data.len();
            data.extend(row);
            let len = data.len() - before;

            if height == 0 {
                width = len;
            } else {
                assert_eq!(len, width, "row {} has a different length than row 0", height);
            }
            height += 1;
        }

        assert!(width > 0, "grid must not be empty");

        Grid {
            width,
            height,
            data,
        }
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    /// The value at `(x, y)`, or `None` if it's outside the grid
    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.in_bounds(x, y).then(|| &self.data[self.index(x, y)])
    }

    /// Set the value at `(x, y)`. Panics if it's outside the grid.
    pub fn set(&mut self, x: usize, y: usize, value: T) {
        assert!(
            self.in_bounds(x, y),
            "({}, {}) is outside the {}x{} grid",
            x,
            y,
            self.width,
            self.height
        );
        let i = self.index(x, y);
        self.data[i] = value;
    }

    /// All values in row `y`
    pub fn row(&self, y: usize) -> &[T] {
        assert!(y < self.height, "row {} is outside the grid", y);
        &self.data[y * self.width..(y + 1) * self.width]
    }

    /// All values in column `x`, top to bottom
    pub fn col(&self, x: usize) -> impl Iterator<Item = &T> {
        assert!(x < self.width, "column {} is outside the grid", x);
        (0..self.height).map(move |y| &self.data[self.index(x, y)])
    }

    /// Every cell as `((x, y), &value)`, row by row
    pub fn iter(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, value)| ((i % self.width, i / self.width), value))
    }

    /// Position of the first cell equal to `value`, row by row
    pub fn find(&self, value: &T) -> Option<(usize, usize)>
    where
        T: PartialEq,
    {
        self.iter().find(|(_, v)| *v == value).map(|(pos, _)| pos)
    }

    /// Positions of the up/right/down/left neighbors that are inside the grid
    pub fn neighbors4_indices(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
        self.neighbor_indices(x, y, &OFFSETS4)
    }

    /// Values of the up/right/down/left neighbors that are inside the grid
    pub fn neighbors4(&self, x: usize, y: usize) -> impl Iterator<Item = &T> {
        self.neighbors4_indices(x, y)
            .map(|(nx, ny)| &self.data[self.index(nx, ny)])
    }

    /// Positions of all 8 surrounding neighbors that are inside the grid
    pub fn neighbors8_indices(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
        self.neighbor_indices(x, y, &OFFSETS8)
    }

    /// Values of all 8 surrounding neighbors that are inside the grid
    pub fn neighbors8(&self, x: usize, y: usize) -> impl Iterator<Item = &T> {
        self.neighbors8_indices(x, y)
            .map(|(nx, ny)| &self.data[self.index(nx, ny)])
    }

    fn neighbor_indices(
        &self,
        x: usize,
        y: usize,
        offsets: &'static [(isize, isize)],
    ) -> impl Iterator<Item = (usize, usize)> {
        offsets.iter().filter_map(move |&(dx, dy)| {
            let nx = x.checked_add_signed(dx)?;
            let ny = y.checked_add_signed(dy)?;
            self.in_bounds(nx, ny).then_some((nx, ny))
        })
    }
}

/// Prints the grid as it appeared in the input, handy for debugging: `println!("{grid}")`
impl fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (y, row) in self.data.chunks(self.width).enumerate() {
            if y > 0 {
                writeln!(f)?;
            }
            for c in row {
                write!(f, "{}", c)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 4 wide, 3 high
    const EXAMPLE: &str = "\
#.S.
..#.
.E..";

    #[test]
    fn parse_sets_dimensions() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!((grid.width, grid.height), (4, 3));
    }

    #[test]
    #[should_panic(expected = "different length")]
    fn parse_rejects_uneven_rows() {
        Grid::parse("##\n#");
    }

    #[test]
    #[should_panic(expected = "must not be empty")]
    fn parse_rejects_empty_input() {
        Grid::parse("");
    }

    #[test]
    fn parse_tokens_parses_numbers() {
        let grid: Grid<i64> = Grid::parse_tokens("1 2 3\n4  5 -6");
        assert_eq!((grid.width, grid.height), (3, 2));
        assert_eq!(grid.row(1), &[4, 5, -6]);
    }

    #[test]
    fn get_inside_and_outside() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!(grid.get(2, 0), Some(&'S'));
        assert_eq!(grid.get(4, 0), None);
        assert_eq!(grid.get(0, 3), None);
    }

    #[test]
    fn set_changes_value() {
        let mut grid = Grid::parse(EXAMPLE);
        grid.set(1, 1, 'x');
        assert_eq!(grid.get(1, 1), Some(&'x'));
    }

    #[test]
    #[should_panic(expected = "outside the 4x3 grid")]
    fn set_outside_panics() {
        let mut grid = Grid::parse(EXAMPLE);
        grid.set(4, 0, 'x');
    }

    #[test]
    fn row_and_col() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!(grid.row(2), &['.', 'E', '.', '.']);
        assert_eq!(grid.col(2).collect::<String>(), "S#.");
    }

    #[test]
    #[should_panic(expected = "column 4 is outside")]
    fn col_outside_panics() {
        let grid = Grid::parse(EXAMPLE);
        let _ = grid.col(4);
    }

    #[test]
    fn iter_visits_every_cell_with_position() {
        let grid = Grid::parse(EXAMPLE);
        let cells: Vec<_> = grid.iter().collect();
        assert_eq!(cells.len(), 12);
        assert_eq!(cells[0], ((0, 0), &'#'));
        assert_eq!(cells[5], ((1, 1), &'.'));
        assert_eq!(cells[11], ((3, 2), &'.'));
    }

    #[test]
    fn find_returns_first_match() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!(grid.find(&'S'), Some((2, 0)));
        assert_eq!(grid.find(&'E'), Some((1, 2)));
        assert_eq!(grid.find(&'#'), Some((0, 0)));
        assert_eq!(grid.find(&'?'), None);
    }

    #[test]
    fn neighbors4_skips_cells_outside() {
        let grid = Grid::parse(EXAMPLE);
        let corner: Vec<_> = grid.neighbors4_indices(0, 0).collect();
        assert_eq!(corner, vec![(1, 0), (0, 1)]);
        let middle: Vec<_> = grid.neighbors4_indices(1, 1).collect();
        assert_eq!(middle, vec![(1, 0), (2, 1), (1, 2), (0, 1)]);
        assert_eq!(grid.neighbors4(1, 1).collect::<String>(), ".#E.");
    }

    #[test]
    fn neighbors8_skips_cells_outside() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!(grid.neighbors8_indices(0, 0).count(), 3);
        assert_eq!(grid.neighbors8_indices(3, 2).count(), 3);
        assert_eq!(grid.neighbors8_indices(1, 1).count(), 8);
        assert_eq!(grid.neighbors8(1, 1).filter(|&&c| c == '#').count(), 2);
    }

    #[test]
    fn transpose_swaps_rows_and_columns() {
        let grid = Grid::parse(EXAMPLE);
        let t = grid.transpose();
        assert_eq!((t.width, t.height), (3, 4));
        assert_eq!(t.to_string(), "#..\n..E\nS#.\n...");
        assert_eq!(t.transpose(), grid);
    }

    #[test]
    fn display_round_trips() {
        assert_eq!(Grid::parse(EXAMPLE).to_string(), EXAMPLE);
    }
}
