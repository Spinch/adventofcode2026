use std::collections::HashMap;
use std::fs;

fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

pub fn solve(input: &str) -> (u64, u64) {
    let input = parse(input);
    let mut counter = HashMap::new();
    input.iter().for_each(|x| {
        counter.entry(x).and_modify(|x| *x += 1).or_insert(1);
    });
    let mut counter = counter.into_iter().collect::<Vec<_>>();

    counter.select_nth_unstable_by(2, |a, b| b.1.cmp(&a.1));
    let ans1 = counter.iter().take(3).map(|(x, _)| **x as u64).product();

    counter.select_nth_unstable_by(2, |a, b| a.1.cmp(&b.1));
    let ans2 = counter.iter().take(3).map(|(x, _)| **x as u64).product();

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day01_0.txt")
                    .unwrap()
                    .as_str()
            ),
            (186276, 193050)
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
