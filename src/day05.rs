use itertools::Itertools;
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::sync::LazyLock;

static RE: std::sync::LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\[(?:(?<append>\d)|\*(?<multiply>\d)|\/(?<divide>\d)|(?<replace>(?<a>\d)->(?<b>\d))|(?<oct>oct)|(?<bksp>bksp))\]$").unwrap()
});

#[derive(Clone, Debug, Copy)]
enum Buttons {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Buttons> {
    input
        .trim()
        .split(' ')
        .map(|button_str| {
            let c = RE.captures(button_str).unwrap();
            if let Some(a) = c.name("append") {
                Buttons::Append(a.as_str().parse::<u8>().unwrap())
            } else if let Some(a) = c.name("multiply") {
                Buttons::Multiply(a.as_str().parse::<u8>().unwrap())
            } else if let Some(a) = c.name("divide") {
                Buttons::Divide(a.as_str().parse::<u8>().unwrap())
            } else if let Some(_) = c.name("replace") {
                Buttons::Replace(
                    c["a"].chars().next().unwrap(),
                    c["b"].chars().next().unwrap(),
                )
            } else if let Some(_) = c.name("oct") {
                Buttons::Oct
            } else if let Some(_) = c.name("bksp") {
                Buttons::Bksp
            } else {
                panic!("unknown button: {}", button_str)
            }
        })
        .collect::<Vec<_>>()
}

fn one_operation(value: u64, button: &Buttons) -> u64 {
    match button {
        Buttons::Append(n) => value * 10 + *n as u64,
        Buttons::Multiply(n) => value * *n as u64,
        Buttons::Divide(n) => value / *n as u64,
        Buttons::Replace(n, m) => value
            .to_string()
            .replace(*n, &m.to_string())
            .parse()
            .unwrap(),
        Buttons::Oct => format!("{:o}", value).parse().unwrap(),
        Buttons::Bksp => value / 10,
    }
}

pub fn solve(input: &str) -> (u64, u64) {
    let mut buttons = parse(input);
    buttons.push(Buttons::Multiply(1));
    let mut possible_outputs = HashSet::new();
    for buttons_press in itertools::repeat_n(buttons.iter().copied(), 3).multi_cartesian_product() {
        let mut value = 0;
        for button in buttons_press.iter() {
            value = one_operation(value, button);
        }
        possible_outputs.insert(value);
    }

    let ans1 = possible_outputs.iter().sum::<u64>();

    let mut outputs = VecDeque::new();
    outputs.push_back(0);
    let mut possible_outputs = HashSet::new();
    possible_outputs.insert(0);
    while !outputs.is_empty() {
        let value = outputs.pop_front().unwrap();
        for button in buttons.iter() {
            let new_value = one_operation(value, button);
            if new_value < 10000 && !possible_outputs.contains(&new_value) {
                possible_outputs.insert(new_value);
                outputs.push_back(new_value);
            }
        }
    }

    let ans2 = possible_outputs.iter().sum::<u64>();

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day05_0.txt")
                    .unwrap()
                    .as_str()
            ),
            (4268, 35332647)
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
