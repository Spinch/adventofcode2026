use crate::utils::utils::a_star_search;
use grid::Grid;
use priority_queue::DoublePriorityQueue;
use std::collections::HashMap;
use std::fs;

fn parse(input: &str) -> Vec<Vec<(Grid<bool>, (usize, usize), (usize, usize))>> {
    input
        .split("\n\n")
        .map(|chunk| {
            let chunk_vec = chunk.chars().filter(|x| !x.is_whitespace()).collect();
            let chunk_cols = chunk.lines().next().unwrap().chars().count();
            let chunk_grid = grid::Grid::from_vec(chunk_vec, chunk_cols);
            assert!(chunk_grid.iter_row(0).all(|x| *x == '#'));
            assert!(
                chunk_grid
                    .iter_row(chunk_grid.rows() - 1)
                    .all(|x| *x == '#')
            );
            assert!(chunk_grid.iter_col(0).all(|x| *x == '#'));
            assert!(
                chunk_grid
                    .iter_col(chunk_grid.cols() - 1)
                    .all(|x| *x == '#')
            );
            let mut col_separators = vec![];
            for (col_i, mut col) in chunk_grid.iter_cols().enumerate() {
                if col.all(|x| *x == '#') {
                    col_separators.push(col_i);
                }
            }
            col_separators
                .windows(2)
                .map(|cols| {
                    let col1 = cols[0];
                    let col2 = cols[1];
                    let mut grid_ocupied = Grid::new(chunk_grid.rows() - 2, col2 - col1 - 1);
                    let mut start: Option<(usize, usize)> = None;
                    let mut target: Option<(usize, usize)> = None;
                    for ir in 0..chunk_grid.rows() - 2 {
                        for ic in 0..col2 - col1 - 1 {
                            let ocupied = match chunk_grid[(1 + ir, col1 + 1 + ic)] {
                                '#' => true,
                                '.' => false,
                                '@' => {
                                    if start.is_some() {
                                        panic!(
                                            "Found start at ({},{}), while it is already ({},{})",
                                            ir,
                                            ic,
                                            start.unwrap().0,
                                            start.unwrap().1
                                        );
                                    }
                                    start = Some((ir, ic));
                                    false
                                }
                                'S' => {
                                    if target.is_some() {
                                        panic!(
                                            "Found start at ({},{}), while it is already ({},{})",
                                            ir,
                                            ic,
                                            target.unwrap().0,
                                            target.unwrap().1
                                        );
                                    }
                                    target = Some((ir, ic));
                                    false
                                }
                                c => panic!("invalid character {}", c),
                            };
                            grid_ocupied[(ir, ic)] = ocupied;
                        }
                    }
                    assert!(
                        !grid_ocupied
                            .iter_rows()
                            .map(|mut row| row.all(|c| *c == true))
                            .any(|x| x == true)
                    );
                    (grid_ocupied, start.unwrap(), target.unwrap())
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

fn distance_parallel(from: &Vec<(usize, usize)>, to: &Vec<(usize, usize)>) -> u64 {
    assert_eq!(from.len(), to.len());
    from.iter()
        .zip(to)
        .map(|(f, t)| crate::utils::utils::distance(*f, *t))
        .max()
        .unwrap()
}

fn equal_parallel(v1: &Vec<(usize, usize)>, v2: &Vec<(usize, usize)>) -> bool {
    assert_eq!(v1.len(), v2.len());
    v1.iter().zip(v2).map(|(x, y)| *x == *y).all(|x| x)
}

pub fn a_star_search_parallel(
    occupancy_grid: &Vec<&Grid<bool>>,
    start: &Vec<(usize, usize)>,
    target: &Vec<(usize, usize)>,
) -> Option<u64> {
    assert_eq!(start.len(), occupancy_grid.len());
    assert_eq!(start.len(), target.len());
    let mut g_score = HashMap::new();
    g_score.insert(start.clone(), 0);
    let mut search_queue: DoublePriorityQueue<Vec<(usize, usize)>, u64> =
        DoublePriorityQueue::new();
    search_queue.push(start.clone(), distance_parallel(start, target));
    while !search_queue.is_empty() {
        let (coord, _) = search_queue.pop_min().unwrap();
        if equal_parallel(&coord, &target) {
            break;
        }
        let next_g_score = g_score[&coord] + 1;
        // for neighbor in neighbors4(&occupancy_grid, coord) {
        for d in crate::utils::utils::DIRECTION4 {
            let neighbor = coord
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let current_grid = &occupancy_grid[i];
                    let new_x = c.0 as isize + d.0;
                    let new_y = c.1 as isize + d.1;
                    if new_x < 0
                        || new_y < 0
                        || new_x >= current_grid.cols() as isize
                        || new_y >= current_grid.rows() as isize
                    {
                        *c
                    } else {
                        let new_coord = (new_x as usize, new_y as usize);
                        match current_grid[new_coord] {
                            true => *c,
                            false => new_coord,
                        }
                    }
                })
                .collect::<Vec<_>>();
            let g_score_entry = g_score.entry(neighbor.clone()).or_insert(u64::MAX);
            if next_g_score < *g_score_entry {
                let next_f_score = next_g_score + distance_parallel(target, &neighbor);
                *g_score_entry = next_g_score;
                search_queue.push(neighbor, next_f_score);
            }
        }
    }

    let target_g_score = g_score[target];
    if target_g_score != u64::MAX {
        Some(target_g_score)
    } else {
        None
    }
}

pub fn solve(input: &str) -> (u64, u64) {
    let data = parse(input);
    let ans1 = data
        .iter()
        .map(|chunk| {
            chunk
                .iter()
                .map(|(field, start, target)| a_star_search(field, *start, *target).unwrap())
                .sum::<u64>()
        })
        .product();

    let ans2 = data
        .iter()
        .map(|chunk| {
            let grids: Vec<_> = chunk.iter().map(|(field, _, _)| field).collect();
            let starts: Vec<_> = chunk.iter().map(|(_, start, _)| *start).collect();
            let targets: Vec<_> = chunk.iter().map(|(_, _, target)| *target).collect();
            a_star_search_parallel(&grids, &starts, &targets).unwrap()
        })
        .product();

    (ans1, ans2)
}

pub fn run(input: &str, test: bool) {
    if test {
        assert_eq!(
            solve(
                fs::read_to_string("test_data/day10_0.txt")
                    .unwrap()
                    .as_str()
            ),
            (48384, 21 * 16 * 34)
        );
    }
    let ans = solve(input);
    println!("{}, {}", ans.0, ans.1);
}
