use anyhow::Result;

use aoc_common::utils::grid::Grid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: isize,
    y: isize,
}

struct Forest {
    width: isize,
    height: isize,
    trees: Vec<Point>,   // Coordinates of every '#' cell for pair iteration
    has_tree: Vec<bool>, // Flat row-major lookup table (y * width + x)
}

impl Forest {
    fn from_input(input: &str) -> Result<Self> {
        let grid = Grid::from_input(input)?;
        let width = grid.width();
        let height = grid.height();
        let mut trees = Vec::new();
        let mut has_tree = vec![false; width * height];

        for y in 0..height {
            for x in 0..width {
                if grid.get(x, y) == Some(&'#') {
                    has_tree[y * width + x] = true;
                    trees.push(Point {
                        x: x as isize,
                        y: y as isize,
                    });
                }
            }
        }

        Ok(Self {
            width: width as isize,
            height: height as isize,
            trees,
            has_tree,
        })
    }

    #[inline]
    fn contains(&self, x: isize, y: isize) -> bool {
        // Reject out-of-bounds coordinates before indexing the flat grid
        x >= 0
            && y >= 0
            && x < self.width
            && y < self.height
            && self.has_tree[(y as usize) * (self.width as usize) + (x as usize)]
    }
}

fn count_squares<F>(input: &str, mut is_candidate_diag: F) -> Result<String>
where
    F: FnMut(isize, isize) -> bool,
{
    let forest = Forest::from_input(input)?;
    let n = forest.trees.len();
    let mut diag_matches = 0usize;

    // Only visit unordered pairs (i < j) so each diagonal is checked once
    for i in 0..n {
        let p1 = forest.trees[i];
        for &p2 in &forest.trees[i + 1..] {
            let dx = p2.x - p1.x;
            let dy = p2.y - p1.y;

            // Opposite corners of a square must have equal parity (dx + dy even)
            if !is_candidate_diag(dx, dy) || (dx + dy).rem_euclid(2) != 0 {
                continue;
            }

            // Twice the midpoint coordinates; rotating (dx/2, dy/2) by 90° gives the other corners
            let sx = p1.x + p2.x;
            let sy = p1.y + p2.y;

            let q1x = (sx - dy).div_euclid(2);
            let q1y = (sy + dx).div_euclid(2);
            let q2x = (sx + dy).div_euclid(2);
            let q2y = (sy - dx).div_euclid(2);

            if forest.contains(q1x, q1y) && forest.contains(q2x, q2y) {
                diag_matches += 1;
            }
        }
    }

    // Each square has 2 diagonals, so divide matched diagonals by 2
    Ok((diag_matches / 2).to_string())
}

pub(crate) fn part1(input: &str) -> Result<String> {
    // Axis-aligned squares have diagonals at 45°/135° (|dx| == |dy| > 0)
    count_squares(input, |dx, dy| dx != 0 && dx.abs() == dy.abs())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    // Allow any non-zero diagonal to include rotated/tilted squares
    count_squares(input, |dx, dy| dx != 0 || dy != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SQUARE_1: &str = "\
#...#
.....
.....
.....
#...#";

    const ONE_SQUARE_2: &str = "\
.#..#
.....
.....
.#..#
.....";

    const ONE_SQUARE_3: &str = "\
.....
.....
.##..
.##..
.....";

    const ONE_SQUARE_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const TWO_SQUARES_1: &str = "\
#..#
.##.
.##.
#..#";

    const TWO_SQUARES_2: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const TWO_SQUARES_3: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const TWO_SQUARES_4: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const FIVE_SQUARES: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const THIRTY_SQUARES: &str = "\
#####
#####
#####
#####
#####";

    const ROTATED_ONE_SQUARE_1: &str = "\
.#...
....#
.....
#....
...#.";

    const ROTATED_ONE_SQUARE_2: &str = "\
..#..
.....
#...#
.....
..#..";

    const ROTATED_ONE_SQUARE_3: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

    const SIX_SQUARES_1: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const SIX_SQUARES_2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const ONE_HUNDRED_NINETY_SIX_SQUARES: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part1() {
        let examples = [
            (ONE_SQUARE_1, "1"),
            (ONE_SQUARE_2, "1"),
            (ONE_SQUARE_3, "1"),
            (ONE_SQUARE_4, "1"),
            (TWO_SQUARES_1, "2"),
            (TWO_SQUARES_2, "2"),
            (TWO_SQUARES_3, "2"),
            (TWO_SQUARES_4, "2"),
            (FIVE_SQUARES, "5"),
            (THIRTY_SQUARES, "30"),
        ];

        for (input, expected) in examples {
            assert_eq!(part1(input).unwrap(), expected, "input:\n{input}");
        }
    }

    #[test]
    fn test_part2() {
        let examples = [
            (ONE_SQUARE_1, "1"),
            (ROTATED_ONE_SQUARE_1, "1"),
            (ROTATED_ONE_SQUARE_2, "1"),
            (ROTATED_ONE_SQUARE_3, "1"),
            (SIX_SQUARES_1, "6"),
            (SIX_SQUARES_2, "6"),
            // This is also a Part 1 example, where it contains only 1 square.
            (ONE_SQUARE_4, "5"),
            (ONE_HUNDRED_NINETY_SIX_SQUARES, "196"),
        ];

        for (input, expected) in examples {
            assert_eq!(part2(input).unwrap(), expected, "input:\n{input}");
        }
    }
}
