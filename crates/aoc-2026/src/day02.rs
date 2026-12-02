use anyhow::{Result, bail};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const START: char = 'r';

#[inline]
fn index_of_waypoint(w: char) -> Result<usize> {
    match w {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => bail!("Invalid current waypoint {w}"),
    }
}

#[inline]
fn distance_between_idx(cur: usize, nxt: usize) -> usize {
    let n = WAYPOINTS.len();
    ((nxt + n - cur - 1) % n) + 1
}

struct Robot {
    current_idx: usize,
}

impl Robot {
    fn new(start: char) -> Self {
        Self {
            current_idx: index_of_waypoint(start).unwrap_or(0),
        }
    }

    fn go(&mut self, program: &str) -> Result<usize> {
        let mut distance = 0;

        for target in program.trim().chars() {
            let target_idx = index_of_waypoint(target)?;
            distance += distance_between_idx(self.current_idx, target_idx);
            self.current_idx = target_idx;
        }

        Ok(distance)
    }

    fn rearrange_program(start: char, program: &str) -> Result<String> {
        let program = program.trim();
        let start_idx = index_of_waypoint(start)?;
        let n = WAYPOINTS.len();

        let mut counts = [0usize; WAYPOINTS.len()];
        let mut total_len = 0usize;

        for ch in program.chars() {
            let idx = index_of_waypoint(ch)?;
            counts[idx] += 1;
            total_len += 1;
        }

        let mut ordered = String::with_capacity(total_len);

        for offset in 0..n {
            let idx = (start_idx + n - offset) % n;
            let ch = WAYPOINTS[idx];
            for _ in 0..counts[idx] {
                ordered.push(ch);
            }
        }

        Ok(ordered)
    }
}

pub(crate) fn part1(input: &str) -> Result<String> {
    let program = input.trim();
    let mut robot = Robot::new(START);
    let distance = robot.go(program)?;
    Ok(distance.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let program = input.trim();
    let rearranged_program = Robot::rearrange_program(START, program)?;
    let mut robot = Robot::new(START);
    let distance = robot.go(&rearranged_program)?;
    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv").unwrap(), "11");
        assert_eq!(part1("vbgyor").unwrap(), "30");
        assert_eq!(part1("vvvvvv").unwrap(), "35");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Robot::rearrange_program(START, "vrvbvg").unwrap(), "rvvvbg");

        assert_eq!(part2("vrvbvg").unwrap(), "33");
        assert_eq!(part2("groovyyoyo").unwrap(), "55");
        assert_eq!(part2("roygbvroygbvroygbv").unwrap(), "103");
    }
}
