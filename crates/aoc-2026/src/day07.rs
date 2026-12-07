//! Every instruction is a linear constraint on the locations, and duplicate
//! definitions are additional (not overriding) constraints. Some names, such
//! as `X`, are never defined directly but are still pinned down by the full
//! system. We let Z3 solve the constraints, using doubled coordinates so the
//! midpoint relations stay integral.
//!
//! A model alone is not enough: the system is underdetermined, so Z3 may pick
//! any values for the free variables. We therefore check that the requested
//! coordinate cannot take a different value.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};
use z3::{SatResult, Solver, ast::Int};

pub(crate) fn part1(input: &str) -> Result<String> {
    solve(input, "SHOVEL")
}

pub(crate) fn part2(input: &str) -> Result<String> {
    solve(input, "X")
}

type Value = i64;

/// One instruction, with names interned to dense integer ids.
#[derive(Debug, Clone)]
enum Rule {
    At { x: Value, y: Value },
    From { target: usize, dx: Value, dy: Value },
    Between { a: usize, b: usize },
}

#[derive(Debug, Clone)]
struct Instruction {
    name: usize,
    rule: Rule,
}

/// Parses the input, interning every name it mentions.
fn parse(input: &str) -> Result<(Vec<Instruction>, HashMap<String, usize>)> {
    fn parse_pair(s: &str) -> Result<(Value, Value)> {
        let (x, y) = s
            .trim()
            .split_once(',')
            .with_context(|| format!("expected 'x,y', got '{s}'"))?;
        Ok((x.trim().parse()?, y.trim().parse()?))
    }

    fn intern(names: &mut HashMap<String, usize>, name: &str) -> usize {
        if let Some(&id) = names.get(name) {
            return id;
        }
        let id = names.len();
        names.insert(name.to_string(), id);
        id
    }

    let mut names = HashMap::new();
    let mut instructions = Vec::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line
            .split_once(" is ")
            .with_context(|| format!("expected '<name> is <rule>', got '{line}'"))?;
        let name = intern(&mut names, name.trim());

        let rule = if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = parse_pair(coords)?;
            Rule::At { x, y }
        } else if let Some((offset, target)) = rest.split_once(" from ") {
            let (dx, dy) = parse_pair(offset)?;
            let target = intern(&mut names, target.trim());
            Rule::From { target, dx, dy }
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair
                .split_once(" and ")
                .with_context(|| format!("expected '<a> and <b>', got '{pair}'"))?;
            let a = intern(&mut names, a.trim());
            let b = intern(&mut names, b.trim());
            Rule::Between { a, b }
        } else {
            bail!("unrecognized rule '{rest}' for '{line}'");
        };

        instructions.push(Instruction { name, rule });
    }

    Ok((instructions, names))
}

fn solve(input: &str, target_name: &str) -> Result<String> {
    let (instructions, names) = parse(input)?;
    let target = *names
        .get(target_name)
        .with_context(|| format!("name {target_name} does not appear in the input"))?;

    let n = names.len();

    // Doubled coordinates: a point is (2*x, 2*y), so a midpoint relation
    // becomes 2*C = A + B and never introduces fractions.
    let xs: Vec<Int> = (0..n).map(|_| Int::fresh_const("x")).collect();
    let ys: Vec<Int> = (0..n).map(|_| Int::fresh_const("y")).collect();

    let solver = Solver::new();
    for instruction in &instructions {
        let x = &xs[instruction.name];
        let y = &ys[instruction.name];

        match instruction.rule {
            Rule::At { x: ax, y: ay } => {
                solver.assert(x.eq(Int::from_i64(2 * ax)));
                solver.assert(y.eq(Int::from_i64(2 * ay)));
            }
            Rule::From {
                target: dependency,
                dx,
                dy,
            } => {
                solver.assert(Int::sub(&[x, &xs[dependency]]).eq(Int::from_i64(2 * dx)));
                solver.assert(Int::sub(&[y, &ys[dependency]]).eq(Int::from_i64(2 * dy)));
            }
            Rule::Between { a, b } => {
                let two = Int::from_i64(2);
                solver.assert(Int::mul(&[x, &two]).eq(Int::add(&[&xs[a], &xs[b]])));
                solver.assert(Int::mul(&[y, &two]).eq(Int::add(&[&ys[a], &ys[b]])));
            }
        }
    }

    let double_x = forced_value(&solver, &xs[target])?;
    let double_y = forced_value(&solver, &ys[target])?;

    if double_x % 2 != 0 || double_y % 2 != 0 {
        bail!("non-integer result: ({double_x}/2, {double_y}/2)");
    }

    Ok(format!("{},{}", double_x / 2, double_y / 2))
}

/// Returns the only value `expression` can take in the current solver.
///
/// A model gives one arbitrary value when there are free variables, so after
/// reading it we assert its negation: if that is unsatisfiable, the value is
/// forced by the constraints.
fn forced_value(solver: &Solver, expression: &Int) -> Result<Value> {
    match solver.check() {
        SatResult::Sat => {}
        SatResult::Unsat => bail!("the constraints are unsatisfiable"),
        SatResult::Unknown => bail!("Z3 returned 'unknown'"),
    }

    let model = solver
        .get_model()
        .context("Z3 found a solution but failed to produce a model")?;
    let value = model
        .eval(expression, true)
        .with_context(|| format!("Z3 could not evaluate {expression:?}"))?
        .as_i64()
        .context("Z3 returned a non-integer coordinate")?;

    solver.push();
    solver.assert(expression.ne(Int::from_i64(value)));
    let result = solver.check();
    solver.pop(1)?;

    match result {
        SatResult::Unsat => Ok(value),
        SatResult::Sat => bail!("the requested coordinates are not uniquely determined"),
        SatResult::Unknown => bail!("Z3 returned 'unknown' while checking uniqueness"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        assert_eq!(part1(PART1_INPUT).unwrap(), "10185,13797");
    }

    #[test]
    fn test_part2_uses_duplicate_definitions() {
        // X is never defined directly. The two descriptions of JQ both have the
        // same midpoint, TKVK, so they force X and GBJ to be the same point.
        let input = "\
GBJ is at 10,20
JQ is between X and TKVK
JQ is between GBJ and TKVK";

        assert_eq!(part2(input).unwrap(), "10,20");
    }
}
