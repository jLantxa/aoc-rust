use anyhow::{Result, anyhow};

use aoc_common::utils::grid::Grid;

pub(crate) fn part1(input: &str) -> Result<String> {
    let board = parse_grid(input)?;
    let solved = solve_board(&board);
    Ok(print_time_of(&solved).to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let board = parse_grid(input)?;
    let solved = solve_board_single_loop(&board).ok_or_else(|| anyhow!("No solution"))?;
    Ok(print_time_of(&solved).to_string())
}

type Board = Grid<char>;

const fn trace_cost(c: &char) -> u64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn parse_grid(input: &str) -> Result<Board> {
    Board::from_input(input.trim())
}

// (ch, connects[N,E,S,W])
const SHAPES: [(char, [bool; 4]); 6] = [
    ('|', [true, false, true, false]),
    ('-', [false, true, false, true]),
    ('F', [false, true, true, false]),
    ('7', [false, false, true, true]),
    ('L', [true, true, false, false]),
    ('J', [true, false, false, true]),
];
const DIRS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn mask_of(ch: char) -> u8 {
    match ch {
        '#' => 0,
        '.' => 0b11_1111,
        _ => SHAPES
            .iter()
            .position(|(c, _)| *c == ch)
            .map_or(0, |i| 1 << i),
    }
}
fn char_of(mask: u8) -> Option<char> {
    SHAPES
        .iter()
        .enumerate()
        .find(|(i, _)| mask == (1u8 << *i))
        .map(|(_, (c, _))| *c)
}
fn idx(w: isize, x: isize, y: isize) -> usize {
    (y as usize) * (w as usize) + (x as usize)
}

fn propagate(w: isize, h: isize, m: &mut [u8]) -> bool {
    loop {
        let mut changed = false;
        for y in 0..h {
            for x in 0..w {
                let cur = m[idx(w, x, y)];
                if cur == 0 || cur.count_ones() == 1 {
                    continue;
                }
                let mut new = 0u8;
                for (si, (_, conn)) in SHAPES.iter().enumerate() {
                    let bit = 1u8 << si;
                    if cur & bit == 0 {
                        continue;
                    }
                    let ok = (0..4).all(|d| {
                        let wants = conn[d];
                        let (nx, ny) = (x + DIRS[d].0, y + DIRS[d].1);
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            return !wants;
                        }
                        let nm = m[idx(w, nx, ny)];
                        if nm == 0 {
                            return !wants;
                        }
                        let opp = d ^ 2;
                        (0..6).any(|nsi| nm & (1 << nsi) != 0 && SHAPES[nsi].1[opp] == wants)
                    });
                    if ok {
                        new |= bit;
                    }
                }
                if new == 0 {
                    return false;
                }
                if new != cur {
                    m[idx(w, x, y)] = new;
                    changed = true;
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

fn masks_from_board(board: &Board) -> (isize, isize, Vec<u8>) {
    let (w, h) = (board.width() as isize, board.height() as isize);
    (w, h, board.iter().map(|(_, c)| mask_of(*c)).collect())
}

fn loop_ok(w: isize, h: isize, m: &[u8], total: usize) -> bool {
    let Some(start) = m.iter().position(|&v| v != 0) else {
        return false;
    };
    let (sx, sy) = ((start % w as usize) as isize, (start / w as usize) as isize);
    let Some(si) = (0..6).find(|&k| m[start] == (1u8 << k)) else {
        return false;
    };
    let Some(d0) = (0..4).find(|&d| SHAPES[si].1[d]) else {
        return false;
    };
    let (mut px, mut py, mut cx, mut cy) = (sx, sy, sx + DIRS[d0].0, sy + DIRS[d0].1);
    let mut count = 1usize;
    while (cx, cy) != (sx, sy) {
        if cx < 0 || cy < 0 || cx >= w || cy >= h {
            return false;
        }
        let i = idx(w, cx, cy);
        let Some(si) = (0..6).find(|&k| m[i] == (1u8 << k)) else {
            return false;
        };
        count += 1;
        let mut next = None;
        for d in 0..4 {
            if !SHAPES[si].1[d] {
                continue;
            }
            let (nx, ny) = (cx + DIRS[d].0, cy + DIRS[d].1);
            if (nx, ny) != (px, py) {
                next = Some((nx, ny));
                break;
            }
        }
        let Some((nx, ny)) = next else {
            return false;
        };
        (px, py, cx, cy) = (cx, cy, nx, ny);
    }
    count == total
}

fn has_small_loop(w: isize, h: isize, m: &[u8], total: usize) -> bool {
    let mut seen = vec![false; m.len()];
    for y in 0..h {
        for x in 0..w {
            let i0 = idx(w, x, y);
            if m[i0].count_ones() != 1 || seen[i0] {
                continue;
            }
            let (mut px, mut py, mut cx, mut cy) = (-1, -1, x, y);
            let mut count = 0usize;
            loop {
                let ci = idx(w, cx, cy);
                if m[ci].count_ones() != 1 || seen[ci] {
                    break;
                }
                seen[ci] = true;
                count += 1;
                let Some(si) = (0..6).find(|&k| m[ci] == (1u8 << k)) else {
                    break;
                };
                let mut next = None;
                for d in 0..4 {
                    if !SHAPES[si].1[d] {
                        continue;
                    }
                    let (nx, ny) = (cx + DIRS[d].0, cy + DIRS[d].1);
                    if (nx, ny) != (px, py) {
                        next = Some((nx, ny));
                        break;
                    }
                }
                let Some((nx, ny)) = next else {
                    break;
                };
                if (nx, ny) == (x, y) {
                    return count < total;
                }
                (px, py, cx, cy) = (cx, cy, nx, ny);
            }
        }
    }
    false
}

fn search_loop(w: isize, h: isize, m: &mut [u8], total: usize) -> bool {
    if !propagate(w, h, m) || has_small_loop(w, h, m, total) {
        return false;
    }
    let mut best: Option<(usize, u32)> = None;
    for (i, &mask) in m.iter().enumerate() {
        let c = mask.count_ones();
        if c > 1 && best.is_none_or(|(_, b)| c < b) {
            best = Some((i, c));
            if c == 2 {
                break;
            }
        }
    }
    let Some((i, _)) = best else {
        return loop_ok(w, h, m, total);
    };
    let opts = m[i];
    for si in 0..6u8 {
        let bit = 1u8 << si;
        if opts & bit == 0 {
            continue;
        }
        let mut m2 = m.to_vec();
        m2[i] = bit;
        if search_loop(w, h, &mut m2, total) {
            m.copy_from_slice(&m2);
            return true;
        }
    }
    false
}

fn solve_board(board: &Board) -> Board {
    let (w, h, mut m) = masks_from_board(board);
    let _ = propagate(w, h, &mut m);
    board_from_masks(board, w, h, &m)
}

fn solve_board_single_loop(board: &Board) -> Option<Board> {
    let (w, h, mut m) = masks_from_board(board);
    let total = m.iter().filter(|&&v| v != 0).count();
    if !search_loop(w, h, &mut m, total) {
        return None;
    }
    Some(board_from_masks(board, w, h, &m))
}

fn board_from_masks(board: &Board, w: isize, h: isize, m: &[u8]) -> Board {
    let mut out = board.clone();
    for y in 0..h as usize {
        for x in 0..w as usize {
            if *board.get(x, y).unwrap() == '.'
                && let Some(ch) = char_of(m[y * (w as usize) + x])
            {
                out[(x, y)] = ch;
            }
        }
    }
    out
}

fn print_time_of(board: &Board) -> u64 {
    let mut cost = 0;
    for i in 0..board.width() {
        for j in 0..board.height() {
            let base = trace_cost(board.get(i, j).expect("cell"));
            let factor = (1 + j + (i * 1000)) as u64;
            cost += base * factor;
        }
    }
    cost
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const A_SOLVED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const TINY_GRID: &str = "\
F-7
|#|
L-J";

    const B: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const B_SOLVED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    #[test]
    fn test_part1() -> Result<()> {
        let a = Board::from_input(A)?;
        let a_solved = Board::from_input(A_SOLVED)?;
        let b = Board::from_input(B)?;
        let b_solved = Board::from_input(B_SOLVED)?;
        let tiny = Board::from_input(TINY_GRID)?;

        assert_eq!(solve_board(&a), a_solved);
        assert_eq!(solve_board(&b), b_solved);
        assert_eq!(print_time_of(&tiny), 50104);
        assert_eq!(part1(B)?, "1853455");

        Ok(())
    }

    const A_LOOP: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const B_LOOP: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    #[test]
    fn test_part2() -> Result<()> {
        let a = Board::from_input(A)?;
        let a_loop = Board::from_input(A_LOOP)?;
        let b = Board::from_input(B)?;
        let b_loop = Board::from_input(B_LOOP)?;

        assert_eq!(solve_board_single_loop(&a).unwrap(), a_loop);
        assert_eq!(print_time_of(&a_loop), 662985);
        assert_eq!(solve_board_single_loop(&b).unwrap(), b_loop);
        assert_eq!(print_time_of(&b_loop), 2663193);
        assert_eq!(part2(B)?, "2663193");
        Ok(())
    }
}
