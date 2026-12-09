use regex::Regex;
use std::fs;
use std::sync::LazyLock;

static RE: std::sync::LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Seed: (?<seed>\w+)[\n\r]+Password start: (?<start>\d+)[\n\r]Password length: (?<length>\d+)").unwrap()
});

fn parse(input: &str) -> (&str, usize, usize) {
    let c = RE.captures(input).unwrap();
    let seed = c.name("seed").unwrap().as_str();
    let start = c.name("start").unwrap().as_str().parse::<usize>().unwrap();
    let length = c.name("length").unwrap().as_str().parse::<usize>().unwrap();
    (seed, start, length)
}

fn decode(mut i: usize, len: usize) -> usize {
    while i > len {
        i -= len;
        let k = (((8. * (i as f32) + 1.).sqrt() - 1.) / 2.).ceil() as usize;
        let ik = i - k * (k - 1) / 2;
        i = 2 * k - 1 - ik + 1;
    }
    i
}

pub fn solve(input: &str) -> (String, String) {
    let (seed, start, length) = parse(input);
    let seed = seed.chars().collect::<Vec<char>>();

    let ans1 = (start..start + length)
        .map(|i| decode(i, seed.len()))
        .map(|i| seed[i - 1])
        .collect();
    // let ans: String = converted_ind.into_iter().map(|i| seed[i-1]).collect();
    let ans2 = (start + 100000000000000..start + 100000000000000 + length)
        .map(|i| decode(i, seed.len()))
        .map(|i| seed[i - 1])
        .collect();

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day08_0.txt")
                    .unwrap()
                    .as_str()
            ),
            ("dceacbed".to_string(), "edebcaac".to_string())
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
