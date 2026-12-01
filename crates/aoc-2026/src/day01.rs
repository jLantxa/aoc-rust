use std::collections::HashMap;

use anyhow::{Context, Result};

struct IdCounter {
    counts: HashMap<u64, usize>,
}

impl IdCounter {
    fn from_input(input: &str) -> Result<Self> {
        let mut counts = HashMap::new();

        for (idx, raw_line) in input.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }

            let id = line
                .parse::<u64>()
                .with_context(|| format!("Invalid integer ID on line {}", idx + 1))?;
            *counts.entry(id).or_insert(0) += 1;
        }

        Ok(Self { counts })
    }

    fn sorted_counts(self) -> Vec<(u64, usize)> {
        let mut entries: Vec<(u64, usize)> = self.counts.into_iter().collect();
        entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
        entries
    }
}

pub(crate) fn part1(input: &str) -> Result<String> {
    let product: u64 = IdCounter::from_input(input)?
        .sorted_counts()
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product();

    Ok(product.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let product: u64 = IdCounter::from_input(input)?
        .sorted_counts()
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();

    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "186276");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "193050");
    }
}
