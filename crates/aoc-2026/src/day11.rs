use anyhow::{Result, anyhow, bail};

pub(crate) fn part1(input: &str) -> Result<String> {
    const START: Word = 2026;
    let mut computer = Computer::new(START);

    for line in input.trim().lines() {
        let instruction = Instruction::from_str(line)?;
        computer.exec(&instruction);
    }

    Ok(computer.acc().to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    const TARGET: Word = 2026;

    let instructions: Vec<Instruction> = input
        .trim()
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<_>>()?;

    let mut possible = vec![Interval::new(TARGET, TARGET)];

    for instr in instructions.iter().rev() {
        possible = instr.preimage(&possible);
    }

    let count: Word = possible.iter().map(Interval::len).sum();
    Ok(count.to_string())
}

type Word = i128;

#[derive(Clone, Copy)]
struct Interval {
    lo: Word,
    hi: Word,
}

impl Interval {
    fn new(lo: Word, hi: Word) -> Self {
        Self { lo, hi }
    }

    fn len(&self) -> Word {
        self.hi - self.lo + 1
    }
}

fn normalize(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable_by_key(|interval| (interval.lo, interval.hi));

    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for interval in intervals {
        if let Some(last) = merged.last_mut()
            && interval.lo <= last.hi.saturating_add(1)
        {
            last.hi = last.hi.max(interval.hi);
            continue;
        }
        merged.push(interval);
    }

    merged
}

struct Computer {
    acc: Word,
}

impl Computer {
    fn new(acc: Word) -> Self {
        Self { acc: acc }
    }

    fn acc(&self) -> Word {
        self.acc
    }

    fn exec(&mut self, instruction: &Instruction) -> Word {
        let exec = if let Some(ref cond) = instruction.cond {
            match cond.cmp {
                Cmp::Lt => self.acc < cond.threshold,
                Cmp::Gt => self.acc > cond.threshold,
            }
        } else {
            true
        };

        if exec {
            self.acc = match instruction.op {
                Op::Add(x) => self.acc + x,
                Op::SubFrom(x) => x - self.acc,
            };
        }

        self.acc
    }
}

enum Op {
    Add(Word),
    SubFrom(Word),
}

enum Cmp {
    Lt,
    Gt,
}

struct Condition {
    cmp: Cmp,
    threshold: Word,
}

struct Instruction {
    op: Op,
    cond: Option<Condition>,
}

impl Instruction {
    fn from_str(s: &str) -> Result<Instruction> {
        let rhs = s
            .trim()
            .strip_prefix("acc = ")
            .ok_or_else(|| anyhow!("instruction must start with 'acc = ': {s}"))?;

        let (op_str, cond_str) = match rhs.split_once(" if ") {
            Some((left, right)) => (left.trim(), Some(right.trim())),
            None => (rhs.trim(), None),
        };

        let op = Self::parse_op(op_str)?;
        let cond = cond_str.map(Self::parse_cond).transpose()?;

        Ok(Instruction { op, cond })
    }

    fn preimage(&self, outputs: &[Interval]) -> Vec<Interval> {
        let mut possible = Vec::with_capacity(outputs.len() * 2);

        for &output in outputs {
            let (true_lo, true_hi) = match self.op {
                Op::Add(c) => (output.lo - c, output.hi - c),
                Op::SubFrom(c) => (c - output.hi, c - output.lo),
            };

            let Some(ref cond) = self.cond else {
                possible.push(Interval::new(true_lo, true_hi));
                continue;
            };

            let (lo, hi) = match cond.cmp {
                Cmp::Lt => (true_lo, true_hi.min(cond.threshold - 1)),
                Cmp::Gt => (true_lo.max(cond.threshold + 1), true_hi),
            };
            if lo <= hi {
                possible.push(Interval::new(lo, hi));
            }

            let (lo, hi) = match cond.cmp {
                Cmp::Lt => (output.lo.max(cond.threshold), output.hi),
                Cmp::Gt => (output.lo, output.hi.min(cond.threshold)),
            };
            if lo <= hi {
                possible.push(Interval::new(lo, hi));
            }
        }

        normalize(possible)
    }

    fn parse_op(s: &str) -> Result<Op> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["acc", "+", val] => Ok(Op::Add(val.parse()?)),
            [val, "-", "acc"] => Ok(Op::SubFrom(val.parse()?)),
            _ => bail!("unsupported operation: {s}"),
        }
    }

    fn parse_cond(s: &str) -> Result<Condition> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["acc", "<", val] => Ok(Condition {
                cmp: Cmp::Lt,
                threshold: val.parse()?,
            }),
            ["acc", ">", val] => Ok(Condition {
                cmp: Cmp::Gt,
                threshold: val.parse()?,
            }),
            _ => bail!("unsupported condition: {s}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "3545");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "40");
    }
}
