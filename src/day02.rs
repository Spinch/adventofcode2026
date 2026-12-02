use std::fs;
use std::iter::once;

fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

fn decode(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character: {}", c),
    }
}

pub fn solve(input: &str) -> (u64, u64) {
    let input = parse(input);
    let padded_input: Vec<char> = once('r').chain(input.into_iter()).collect();
    let pairs: Vec<(&char, &char)> = padded_input
        .iter()
        .zip(padded_input.iter().skip(1))
        .collect();
    let ans1 = pairs
        .iter()
        .map(|(a, b)| ((11 + decode(**b) - decode(**a)) % 6 + 1) as u64)
        .sum();

    let mut total = vec![0u32; 6];
    padded_input
        .iter()
        .for_each(|x| total[decode(*x) as usize] += 1);
    let same_symbol_counts = total
        .iter()
        .filter(|n| **n > 0)
        .map(|n| *n - 1)
        .sum::<u32>();
    let mut different_symbol_list: Vec<usize> = total
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, _)| if i > 0 { i } else { 6 })
        .collect();
    different_symbol_list.sort_unstable_by(|a, b| b.cmp(a));
    let different_symbol_steps = different_symbol_list
        .windows(2)
        .map(|x| 6 + x[1] - x[0])
        .sum::<usize>() as u64;
    let ans2 = (same_symbol_counts as u64) * 6 + different_symbol_steps;

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_0.txt")
                    .unwrap()
                    .as_str()
            )
            .0,
            16
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_1.txt")
                    .unwrap()
                    .as_str()
            )
            .0,
            11
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_2.txt")
                    .unwrap()
                    .as_str()
            )
            .0,
            30
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_3.txt")
                    .unwrap()
                    .as_str()
            )
            .0,
            35
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_4.txt")
                    .unwrap()
                    .as_str()
            )
            .1,
            32
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_5.txt")
                    .unwrap()
                    .as_str()
            )
            .1,
            33
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_6.txt")
                    .unwrap()
                    .as_str()
            )
            .1,
            55
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day02_7.txt")
                    .unwrap()
                    .as_str()
            )
            .1,
            103
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
