use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use anyhow::{Result, bail};

use aoc_common::utils::grid::{DIRECTIONS_4, Grid};

type Region = Grid<char>;

const ROBOT: char = '@';
const SHELTER: char = 'S';
const CRYSTAL: char = '#';

pub(crate) fn part1(input: &str) -> Result<String> {
    solve(input, solve_region)
}

pub(crate) fn part2(input: &str) -> Result<String> {
    solve(input, solve_region_broadcast)
}

fn solve(input: &str, solve_region: fn(&Region) -> Result<u64>) -> Result<String> {
    let mut product = 1;

    for region in Region::from_input_regions(input)? {
        product *= solve_region(&region)?;
    }

    Ok(product.to_string())
}

fn is_walkable(tile: char) -> bool {
    tile != CRYSTAL
}

/// Distance from every walkable tile to its nearest shelter.
fn nearest_shelter_distances(region: &Region) -> Vec<Option<usize>> {
    let width = region.width();
    let mut distances = vec![None; width * region.height()];
    let mut queue = VecDeque::new();

    for (x, y) in region.positions(|&tile| tile == SHELTER) {
        distances[y * width + x] = Some(0);
        queue.push_back((x, y));
    }

    while let Some((x, y)) = queue.pop_front() {
        let next = distances[y * width + x].unwrap() + 1;

        for (nx, ny) in region.neighbors_4_coords(x, y) {
            let idx = ny * width + nx;
            if is_walkable(region[(nx, ny)]) && distances[idx].is_none() {
                distances[idx] = Some(next);
                queue.push_back((nx, ny));
            }
        }
    }

    distances
}

fn solve_region(region: &Region) -> Result<u64> {
    let width = region.width();
    let distances = nearest_shelter_distances(region);
    let mut total = 0;

    for (x, y) in region.positions(|&tile| tile == ROBOT) {
        let Some(distance) = distances[y * width + x] else {
            bail!("robot at ({x}, {y}) cannot reach a shelter");
        };
        total += distance as u64;
    }

    Ok(total)
}

fn solve_region_broadcast(region: &Region) -> Result<u64> {
    let width = region.width();
    let mut robots: Vec<usize> = region
        .positions(|&tile| tile == ROBOT)
        .into_iter()
        .map(|(x, y)| y * width + x)
        .collect();

    if robots.is_empty() {
        return Ok(0);
    }

    // Robots are interchangeable, so a sorted configuration is one state.
    robots.sort_unstable();

    let distances = nearest_shelter_distances(region);
    let start = robots;

    let Some(start_h) = broadcast_heuristic(&distances, &start) else {
        bail!("a robot cannot reach any shelter");
    };

    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut frontier = BinaryHeap::from([(Reverse(start_h), 0, start)]);

    while let Some((Reverse(_f), g, state)) = frontier.pop() {
        if best.get(&state).copied() != Some(g) {
            continue; // Stale entry from an earlier, worse path.
        }

        if state.iter().all(|&pos| distances[pos] == Some(0)) {
            return Ok(g as u64);
        }

        for &direction in &DIRECTIONS_4 {
            let next = simultaneous_step(region, &state, direction);

            if best.get(&next).is_some_and(|&known| g + 1 >= known) {
                continue;
            }

            let Some(h) = broadcast_heuristic(&distances, &next) else {
                continue; // Some robot can no longer reach any shelter.
            };

            best.insert(next.clone(), g + 1);
            frontier.push((Reverse(g + 1 + h), g + 1, next));
        }
    }

    bail!("no broadcast instruction sequence can shelter every robot")
}

/// The slowest robot sets the floor, because all robots move simultaneously.
fn broadcast_heuristic(distances: &[Option<usize>], positions: &[usize]) -> Option<usize> {
    let mut worst = 0;

    for &pos in positions {
        worst = worst.max(distances[pos]?);
    }

    Some(worst)
}

fn simultaneous_step(
    region: &Region,
    positions: &[usize],
    (dx, dy): (isize, isize),
) -> Vec<usize> {
    let width = region.width();

    let wanted: Vec<usize> = positions
        .iter()
        .map(|&pos| {
            let nx = (pos % width) as isize + dx;
            let ny = (pos / width) as isize + dy;

            if region.is_within_bounds(nx, ny) && is_walkable(region[(nx as usize, ny as usize)])
            {
                ny as usize * width + nx as usize
            } else {
                pos
            }
        })
        .collect();

    let mut next: Vec<usize> = positions
        .iter()
        .zip(&wanted)
        .map(|(&pos, &target)| {
            let contested =
                target != pos && wanted.iter().filter(|&&other| other == target).count() > 1;

            if contested { pos } else { target }
        })
        .collect();

    next.sort_unstable();
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "48384");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "11424");
    }

    #[test]
    fn test_part2_per_region() {
        let regions = Region::from_input_regions(INPUT).unwrap();
        let answers: Vec<u64> = regions
            .iter()
            .map(|region| solve_region_broadcast(region).unwrap())
            .collect();

        // The official part 2 example states 21, 16 and 34 instructions.
        assert_eq!(answers, vec![21, 16, 34]);
    }
}
