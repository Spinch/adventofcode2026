use grid::Grid;
use std::fs;

fn parse(input: &str) -> grid::Grid<bool> {
    let cells = input
        .chars()
        .filter_map(|c| match c.is_whitespace() {
            true => None,
            false => {
                let c = match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("unexpected character '{}'", c),
                };
                Some(c)
            }
        })
        .collect::<Vec<_>>();
    Grid::from_vec(cells, input.lines().next().unwrap().chars().count())
}
pub fn solve(input: &str) -> (u64, u64) {
    let field = parse(input);

    let mut count = 0;
    for ((row, col), value) in field.indexed_iter() {
        if !value {
            continue;
        }
        for d in 1..(field.rows() - row).min(field.cols() - col) {
            if field[(row, col + d)] == true
                && field[(row + d, col)] == true
                && field[(row + d, col + d)] == true
            {
                count += 1;
            }
        }
    }
    let ans1 = count;

    count = 0;
    for ((row, col), value) in field.indexed_iter() {
        if !value {
            continue;
        }
        let dr_limit = (field.rows() - row).min(col + 1);
        for dr in 0..dr_limit {
            let dc_limit = (field.cols() - col).min(field.rows() - row - dr);
            for dc in 1..dc_limit {
                if field[(row + dr, col + dc)] == true
                    && field[(row + dc, col - dr)] == true
                    && field[(row + dr + dc, col + dc - dr)] == true
                {
                    count += 1;
                }
            }
        }
    }
    let ans2 = count;

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        let expected_1 = vec![1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        for i in 0..10 {
            assert_eq!(
                solve(
                    fs::read_to_string(format!("test_data/day03_{:01}.txt", i))
                        .unwrap()
                        .as_str()
                )
                .0,
                expected_1[i]
            );
        }
        let files_ind_2 = vec![0, 10, 11, 12, 13, 14, 15, 16];
        let expected_2 = vec![1, 1, 1, 1, 6, 6, 5, 196];
        for (f, n) in files_ind_2.iter().zip(&expected_2) {
            assert_eq!(
                solve(
                    fs::read_to_string(format!("test_data/day03_{:01}.txt", f))
                        .unwrap()
                        .as_str()
                )
                .1,
                *n
            );
        }
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
