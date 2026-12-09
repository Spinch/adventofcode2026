use grid::Grid;
use std::collections::{HashMap, HashSet};
use std::fs;

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    input
        .trim()
        .lines()
        .map(|line| {
            let mut line_split = line.split('-');
            let first = line_split.next().unwrap().parse::<u32>().unwrap();
            let second = line_split
                .next()
                .unwrap()
                .split(",")
                .map(|x| x.parse::<u32>().unwrap())
                .collect::<Vec<_>>();
            assert!(line_split.next().is_none());
            (first, second)
        })
        .collect()
}

fn build_full_map(input: HashMap<u32, Vec<u32>>) -> HashMap<u32, HashSet<u32>> {
    let mut output = HashMap::new();
    for (first, second) in input {
        for s in second {
            output.entry(s).or_insert_with(HashSet::new).insert(first);
            output.entry(first).or_insert_with(HashSet::new).insert(s);
        }
    }
    output
}

fn build_grid(input: HashMap<u32, HashSet<u32>>) -> Grid<u32> {
    let total_ids = input.len();
    let n = total_ids.isqrt() as usize;
    assert_eq!(n * n, total_ids as usize);
    let mut field = Grid::new(n as usize, n as usize);
    let &corner1 = input.iter().find(|(_, h)| h.len() == 2).unwrap().0;
    field[(0, 0)] = corner1;
    let mut corner1_neighbors = input[&corner1].iter();
    field[(0, 1)] = corner1_neighbors.next().unwrap().clone();
    field[(1, 0)] = corner1_neighbors.next().unwrap().clone();
    assert!(corner1_neighbors.next().is_none());
    for i in 1..n - 1 {
        for j in 0..i {
            let set1 = &input[&field[(i - j - 1, j + 1)]];
            let set2 = &input[&field[(i - j, j)]];
            let mut inters = set1.intersection(set2).cloned().collect::<HashSet<_>>();
            inters.remove(&field[(i - j - 1, j)]);
            assert_eq!(inters.len(), 1);
            field[(i - j, j + 1)] = inters.iter().next().unwrap().clone();
        }

        let mut corner_case_1 = input[&field[(i, 0)]].clone();
        corner_case_1.remove(&field[(i - 1, 0)]);
        corner_case_1.remove(&field[(i, 1)]);
        assert_eq!(corner_case_1.len(), 1);
        field[(i + 1, 0)] = corner_case_1.iter().next().unwrap().clone();

        let mut corner_case_2 = input[&field[(0, i)]].clone();
        corner_case_2.remove(&field[(0, i - 1)]);
        corner_case_2.remove(&field[(1, i)]);
        assert_eq!(corner_case_2.len(), 1);
        field[(0, i + 1)] = corner_case_2.iter().next().unwrap().clone();
    }
    for i in 1..n {
        for j in 0..n - i {
            let set1 = &input[&field[(n - 1 - j, i - 1 + j)]];
            let set2 = &input[&field[(n - 1 - j - 1, i + j)]];
            let mut inters = set1.intersection(set2).cloned().collect::<HashSet<_>>();
            inters.remove(&field[(n - 1 - j - 1, i - 1 + j)]);
            assert_eq!(inters.len(), 1);
            field[(n - 1 - j, i + j)] = inters.iter().next().unwrap().clone();
        }
    }

    field
}

struct Light {
    id: u32,
    coord: (usize, usize),
}

struct Solver {
    field: Grid<u32>,
}

impl Solver {
    fn new(input: &str) -> Solver {
        let data = parse(input);
        let data = build_full_map(data);
        let field = build_grid(data);
        Self { field }
    }

    fn solve1(&self) -> u64 {
        self.field[(self.field.rows() / 2, self.field.cols() / 2)] as u64
    }

    fn solve2(&self, lights: (Light, Light, Light), search_id: u32) -> (i64, i64) {
        let coord0 = self
            .field
            .indexed_iter()
            .find(|c| *c.1 == lights.0.id)
            .unwrap()
            .0;
        let coord1 = self
            .field
            .indexed_iter()
            .find(|c| *c.1 == lights.1.id)
            .unwrap()
            .0;
        let coord2 = self
            .field
            .indexed_iter()
            .find(|c| *c.1 == lights.2.id)
            .unwrap()
            .0;

        let d_ligths_x_1 = lights.1.coord.0 as i64 - lights.0.coord.0 as i64;
        let d_ligths_y_1 = lights.1.coord.1 as i64 - lights.0.coord.1 as i64;
        let mut d_coords_x_1 = coord1.0 as i64 - coord0.0 as i64;
        let mut d_coords_y_1 = coord1.1 as i64 - coord0.1 as i64;

        let swap = if d_ligths_x_1.abs() == d_coords_x_1.abs()
            && d_ligths_y_1.abs() == d_coords_y_1.abs()
        {
            false
        } else if d_ligths_x_1.abs() == d_coords_y_1.abs()
            && d_ligths_y_1.abs() == d_coords_x_1.abs()
        {
            (d_coords_x_1, d_coords_y_1) = (d_coords_y_1, d_coords_x_1);
            true
        } else {
            panic!(
                "Corrdintes diff doesn't match ({},{}) ({},{})",
                d_ligths_x_1, d_ligths_y_1, d_coords_x_1, d_coords_y_1
            );
        };
        let flop_x = if d_ligths_x_1.signum() == d_coords_x_1.signum() {
            false
        } else {
            true
        };
        let flop_y = if d_ligths_y_1.signum() == d_coords_y_1.signum() {
            false
        } else {
            true
        };

        let d_ligths_x_2 = lights.2.coord.0 as i64 - lights.0.coord.0 as i64;
        let d_ligths_y_2 = lights.2.coord.1 as i64 - lights.0.coord.1 as i64;
        let mut d_coords_x_2 = coord2.0 as i64 - coord0.0 as i64;
        let mut d_coords_y_2 = coord2.1 as i64 - coord0.1 as i64;
        if swap {
            assert_eq!(d_ligths_x_2.abs(), d_coords_y_2.abs());
            assert_eq!(d_ligths_y_2.abs(), d_coords_x_2.abs());
            (d_coords_x_2, d_coords_y_2) = (d_coords_y_2, d_coords_x_2);
        } else {
            assert_eq!(d_ligths_x_2.abs(), d_coords_x_2.abs());
            assert_eq!(d_ligths_y_2.abs(), d_coords_y_2.abs());
        }
        if flop_x {
            assert_eq!(d_ligths_x_2.signum(), -1 * d_coords_x_2.signum());
        } else {
            assert_eq!(d_ligths_x_2.signum(), d_coords_x_2.signum());
        }
        if flop_y {
            assert_eq!(d_ligths_y_2.signum(), -1 * d_coords_y_2.signum());
        } else {
            assert_eq!(d_ligths_y_2.signum(), d_coords_y_2.signum());
        }

        let coord_target = self
            .field
            .indexed_iter()
            .find(|c| *c.1 == search_id)
            .unwrap()
            .0;
        let mut d_coords_x_target = coord_target.0 as i64 - coord0.0 as i64;
        let mut d_coords_y_target = coord_target.1 as i64 - coord0.1 as i64;
        if swap {
            (d_coords_y_target, d_coords_x_target) = (d_coords_x_target, d_coords_y_target);
        }
        if flop_x {
            d_coords_x_target = -1 * d_coords_x_target;
        }
        if flop_y {
            d_coords_y_target = -1 * d_coords_y_target;
        }

        (
            d_coords_x_target + lights.0.coord.0 as i64,
            d_coords_y_target + lights.0.coord.1 as i64,
        )
    }
}

pub fn run(input: &str, test: bool) {
    if test {
        let solver = Solver::new(
            fs::read_to_string("test_data/day06_0.txt")
                .unwrap()
                .as_str(),
        );
        assert_eq!(solver.solve1(), 6);
        assert_eq!(
            solver.solve2(
                (
                    Light {
                        id: 1,
                        coord: (11, 20)
                    },
                    Light {
                        id: 2,
                        coord: (10, 22)
                    },
                    Light {
                        id: 3,
                        coord: (12, 20)
                    }
                ),
                7
            ),
            (12, 22)
        );
    }
    let solver = Solver::new(input);
    let ans0 = solver.solve1();
    let ans1 = solver.solve2(
        (
            Light {
                id: 1,
                coord: (47, 30),
            },
            Light {
                id: 2,
                coord: (29, 59),
            },
            Light {
                id: 3,
                coord: (56, 35),
            },
        ),
        2026,
    );
    println!("{}, ({}, {})", ans0, ans1.0, ans1.1);
}
