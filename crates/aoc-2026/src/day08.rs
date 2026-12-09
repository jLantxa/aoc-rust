use anyhow::{Result, anyhow};

pub(crate) fn part1(input: &str) -> Result<String> {
    let key_params = KeyParams::from_str(input)?;
    Ok(key_params.expand_key())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let mut key_params = KeyParams::from_str(input)?;
    key_params.start += 100_000_000_000_000;
    Ok(key_params.expand_key())
}

#[derive(Debug)]
struct KeyParams {
    seed: String,
    start: u128,
    len: usize,
}

impl KeyParams {
    fn from_str(s: &str) -> Result<Self> {
        let mut seed = None;
        let mut start = None;
        let mut len = None;

        for line in s.lines() {
            let Some((k, v)) = line.split_once(':') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "Seed" => seed = Some(v.to_string()),
                "Password start" => start = Some(v.parse().map_err(|_| anyhow!("bad start"))?),
                "Password length" => len = Some(v.parse().map_err(|_| anyhow!("bad len"))?),
                _ => {}
            }
        }

        Ok(Self {
            seed: seed.ok_or_else(|| anyhow!("missing seed"))?,
            start: start.ok_or_else(|| anyhow!("missing start"))?,
            len: len.ok_or_else(|| anyhow!("missing len"))?,
        })
    }

    fn expand_key(&self) -> String {
        if self.start == 0 || self.len == 0 {
            return String::new();
        }

        let seed_chars: Vec<char> = self.seed.chars().collect();
        let l0 = seed_chars.len() as u128;
        if l0 == 0 {
            return String::new();
        }

        let mut out = String::with_capacity(self.len);
        let first_idx = self.start - 1;

        for offset in 0..(self.len as u128) {
            let mut idx = first_idx + offset;

            while idx >= l0 {
                let delta = idx - l0;
                // Find largest n >= 1 such that n * (n - 1) / 2 <= delta.
                let mut lo: u128 = 1;
                let mut hi: u128 = (2 * delta + 1).isqrt() + 2;
                while lo < hi {
                    let mid = lo + (hi - lo).div_ceil(2);
                    let prev_added = mid * (mid - 1) / 2;
                    if prev_added <= delta {
                        lo = mid;
                    } else {
                        hi = mid - 1;
                    }
                }

                let n = lo;
                let prev_added = n * (n - 1) / 2;
                let block_offset = delta - prev_added;
                idx = (2 * n - 2) - block_offset;
            }

            out.push(seed_chars[idx as usize]);
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "edebcaac");
    }
}
