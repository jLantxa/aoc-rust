use anyhow::{Result, bail};

pub(crate) fn part1(input: &str) -> Result<String> {
    let buttons = parse_buttons(input.trim())?;
    Ok(sum_all_reachable(3, &buttons).to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let buttons = parse_buttons(input.trim())?;
    Ok(sum_all_reachable(usize::MAX, &buttons).to_string())
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Backspace,
    Octal,
}

impl Button {
    fn from_str(s: &str) -> Result<Self> {
        let inner = s
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| anyhow::anyhow!("Invalid button format: {}", s))?;

        if let Ok(n) = inner.parse::<u64>() {
            return Ok(Button::Number(n));
        }
        if let Some(n) = inner.strip_prefix('*') {
            return Ok(Button::Multiply(n.parse()?));
        }
        if let Some(n) = inner.strip_prefix('/') {
            return Ok(Button::Divide(n.parse()?));
        }
        if let Some((from, to)) = inner.split_once("->") {
            return Ok(Button::Replace(from.parse()?, to.parse()?));
        }
        match inner {
            "bksp" => Ok(Button::Backspace),
            "oct" => Ok(Button::Octal),
            _ => bail!("Invalid button format: {}", s),
        }
    }
}

fn parse_buttons(input: &str) -> Result<Vec<Button>> {
    input.split_inclusive(']').map(Button::from_str).collect()
}

fn step_value(value: u64, button: &Button) -> u64 {
    let next = match button {
        Button::Number(n) => value.saturating_mul(10).saturating_add(*n),
        Button::Multiply(n) => value.saturating_mul(*n),
        Button::Divide(n) => value / n,
        Button::Replace(a, b) => {
            let replaced = value.to_string().replace(&a.to_string(), &b.to_string());
            if replaced.is_empty() {
                0
            } else {
                replaced.parse::<u64>().expect("Expected a number")
            }
        }
        Button::Backspace => value / 10,
        Button::Octal => format!("{:o}", value)
            .parse::<u64>()
            .expect("Expected a number"),
    };

    if next <= 9999 { next } else { value }
}

fn sum_all_reachable(max_num_presses: usize, buttons: &[Button]) -> u64 {
    let mut visited = [false; 10_000];
    let mut sum = 0_u64;

    let mut frontier = vec![0_u64];
    let mut next_frontier = Vec::new();

    for _ in 0..max_num_presses {
        next_frontier.clear();

        for &value in &frontier {
            for button in buttons {
                let next = step_value(value, button);
                let idx = next as usize;
                if idx < visited.len() && !visited[idx] {
                    visited[idx] = true;
                    sum += next;
                    next_frontier.push(next);
                }
            }
        }

        if next_frontier.is_empty() {
            break;
        }

        std::mem::swap(&mut frontier, &mut next_frontier);
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FancyMicrowave {
        value: u64,
    }

    impl FancyMicrowave {
        fn new() -> Self {
            Self { value: 0 }
        }

        fn press(&mut self, button: &Button) -> u64 {
            self.value = step_value(self.value, button);
            self.value
        }

        fn press_sequence(&mut self, buttons: &[Button]) -> u64 {
            for button in buttons {
                self.press(button);
            }
            self.value
        }
    }

    const INPUT: &str = "\
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]";

    #[test]
    fn test_part1() {
        let mut expectations = vec![(0_u64, Vec::new())];
        for line in INPUT.trim().lines() {
            let (result, buttons_str) = line.trim().split_once(':').expect("Expected ':'");
            expectations.push((
                result.parse().expect("Expected a number"),
                parse_buttons(buttons_str).expect("Expected buttons"),
            ));
        }

        let sum: u64 = expectations
            .into_iter()
            .map(|(expected, buttons)| {
                let actual = FancyMicrowave::new().press_sequence(&buttons);
                assert_eq!(actual, expected);
                actual
            })
            .sum();

        assert_eq!(sum, 4268);
    }

    #[test]
    fn test_part2() {
        let mut buttons = Vec::new();
        for line in INPUT.trim().lines() {
            let (_, buttons_str) = line.trim().split_once(':').expect("Expected ':'");
            buttons.extend(parse_buttons(buttons_str).expect("Expected buttons"));
        }

        let p1: u64 = sum_all_reachable(3, &buttons);
        let p2: u64 = sum_all_reachable(usize::MAX, &buttons);

        assert!(p2 >= p1);
        assert!(p2 <= 9999 * 10000 / 2);
    }
}
