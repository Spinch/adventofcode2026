use std::fs;

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn get_shortest_subset_n(line: &Vec<char>) -> u64 {
    let mut candidates: Vec<Option<Vec<char>>> = Vec::new();
    for (i, c) in line.iter().enumerate() {
        candidates.push(Some(line[0..=i].to_vec()));
        if *c == '?' {
            continue;
        }
        for candidate in candidates.iter_mut() {
            if candidate.is_none() {
                continue;
            }
            let potential_c_n = i % candidate.as_ref().unwrap().len();
            let potential_c = &mut candidate.as_mut().unwrap()[potential_c_n];
            if potential_c == c {
                continue;
            }
            if potential_c == &'?' {
                *potential_c = *c;
                continue;
            }
            *candidate = None;
        }
    }
    let min_length = candidates
        .iter()
        .find(|c| c.is_some())
        .unwrap()
        .as_ref()
        .unwrap()
        .len();
    min_length as u64
}

pub fn solve(input: &str) -> (u64, u64) {
    let input = parse(input);

    let ans1 = input.iter().map(|line| get_shortest_subset_n(&line)).sum();

    let one_line = input.into_iter().flatten().collect::<Vec<_>>();

    let ans2 = get_shortest_subset_n(&one_line);

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day04_0.txt")
                    .unwrap()
                    .as_str()
            )
            .0,
            16
        );
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day04_1.txt")
                    .unwrap()
                    .as_str()
            )
            .1,
            16
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}

//o?yv? o??v?? o??v??? o??v???y
