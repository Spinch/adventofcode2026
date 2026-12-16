use regex::Regex;
use std::fs;
use std::sync::LazyLock;

enum Operation {
    Plus(i64),
    Minus(i64),
}

enum Condition {
    Greater(i64),
    Less(i64),
}

struct Instruction {
    op: Operation,
    cond: Option<Condition>,
}

static RE: std::sync::LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = (?:acc \+ (?<op_plus>-?\d+)|((?<op_minus>-?\d+) - acc))(?: if acc (?<cond><|>) (?<cond_val>-?\d+))?$").unwrap()
});

fn parse(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(|line| {
            let c = RE.captures(line.trim()).unwrap();
            let op = if let Some(a) = c.name("op_plus") {
                Operation::Plus(a.as_str().parse::<i64>().unwrap())
            } else if let Some(a) = c.name("op_minus") {
                Operation::Minus(a.as_str().parse::<i64>().unwrap())
            } else {
                panic!("No matching operation found");
            };
            let cond = if let Some(a) = c.name("cond") {
                let cond_val = c.name("cond_val").unwrap().as_str().parse::<i64>().unwrap();
                match a.as_str() {
                    ">" => Some(Condition::Greater(cond_val)),
                    "<" => Some(Condition::Less(cond_val)),
                    x => panic!("Invalid condition {}", x),
                }
            } else {
                None
            };

            Instruction { op, cond }
        })
        .collect()
}

fn collapse_ranges(mut input: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    input.sort_by(|a, b| a.0.cmp(&b.0));
    let mut output = vec![];
    let mut current = None;
    for range in input.into_iter() {
        if current.is_none() {
            current = Some(range);
            continue;
        }
        if range.0 > current.unwrap().1 {
            output.push(current.unwrap());
            current = Some(range);
        } else {
            current.as_mut().unwrap().1 = current.unwrap().1.max(range.1);
        }
    }
    if let Some(range) = current {
        output.push(range);
    }
    output
}

pub fn solve(input: &str) -> (i64, u64) {
    let instructions = parse(input);

    let mut acc = 2026;
    for instruction in instructions.iter() {
        if let Some(condition) = &instruction.cond {
            match condition {
                Condition::Greater(a) => {
                    if acc <= *a {
                        continue;
                    }
                }
                Condition::Less(a) => {
                    if acc >= *a {
                        continue;
                    }
                }
            }
        }
        match instruction.op {
            Operation::Plus(a) => {
                acc += a;
            }
            Operation::Minus(a) => {
                acc = a - acc;
            }
        }
    }
    let ans1 = acc;

    let mut ranges = vec![(2026, 2027)];
    for instruction in instructions.iter().rev() {
        let mut ranges_next = vec![];
        for range in ranges {
            let res = match instruction.op {
                Operation::Plus(a) => (range.0 - a, range.1 - a),
                Operation::Minus(a) => (a - range.1 + 1, a - range.0 + 1),
            };
            if let Some(condition) = &instruction.cond {
                match condition {
                    Condition::Greater(a) => {
                        if res.1 > *a {
                            ranges_next.push((res.0.max(*a + 1), res.1));
                        }
                        if range.0 <= *a {
                            ranges_next.push((range.0, range.1.min(*a + 1)));
                        }
                    }
                    Condition::Less(a) => {
                        if res.0 < *a {
                            ranges_next.push((res.0, res.1.min(*a)));
                        }
                        if range.1 >= *a {
                            ranges_next.push((range.0.max(*a), range.1));
                        }
                    }
                }
            } else {
                ranges_next.push(res);
            }
        }

        ranges = collapse_ranges(ranges_next);
    }

    let ans2 = ranges.into_iter().map(|(a, b)| (b - a) as u64).sum();

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day11_0.txt")
                    .unwrap()
                    .as_str()
            ),
            (3545, 40)
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
