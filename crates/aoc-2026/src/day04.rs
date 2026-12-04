use anyhow::Result;

fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();
    if n == 0 {
        return 0;
    }

    for l in 1..=n {
        let mut slots: Vec<Option<char>> = vec![None; l];
        let mut valid = true;

        for (i, &c) in chars.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let slot = &mut slots[i % l];
            match *slot {
                Some(existing) if existing != c => {
                    valid = false;
                    break;
                }
                None => *slot = Some(c),
                _ => {}
            }
        }

        if valid {
            return l;
        }
    }

    n
}

pub(crate) fn part1(input: &str) -> Result<String> {
    let total: usize = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum();
    Ok(total.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let combined: String = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    Ok(min_instructions(&combined).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const INPUT2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT1).unwrap(), "16");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT2).unwrap(), "16");
    }
}
