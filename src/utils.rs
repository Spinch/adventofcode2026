pub mod utils {
    use grid::Grid;
    use priority_queue::DoublePriorityQueue;
    use std::option::Option;

    pub const DIRECTION4: &[(isize, isize)] = &[(0, 1), (1, 0), (0, -1), (-1, 0)];

    pub const DIRECTION8: &[(isize, isize)] = &[
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, -1),
        (-1, 0),
        (-1, 1),
    ];

    pub struct NeighborsIterator<'a, T> {
        grid: &'a Grid<T>,
        coord: (usize, usize),
        direction_i: usize,
        directions: &'static [(isize, isize)],
    }

    pub struct Neighbor<'a, T> {
        pub val: &'a T,
        pub coord: (usize, usize),
    }

    impl<'a, T> Iterator for NeighborsIterator<'a, T> {
        type Item = Option<Neighbor<'a, T>>;
        fn next(&mut self) -> Option<Self::Item> {
            if self.direction_i >= self.directions.len() {
                return None;
            }
            let direction = self.directions[self.direction_i];
            self.direction_i += 1;
            let new_x = self.coord.0 as isize + direction.0;
            let new_y = self.coord.1 as isize + direction.1;
            if new_x < 0
                || new_y < 0
                || new_x >= self.grid.cols() as isize
                || new_y >= self.grid.rows() as isize
            {
                return Some(None);
            }
            Some(Some(Neighbor {
                val: &self.grid[(new_x as usize, new_y as usize)],
                coord: (new_x as usize, new_y as usize),
            }))
        }
    }

    pub fn neighbors4<T>(grid: &Grid<T>, coord: (usize, usize)) -> NeighborsIterator<'_, T> {
        NeighborsIterator {
            grid,
            coord,
            direction_i: 0,
            directions: DIRECTION4,
        }
    }
    pub fn neighbors8<T>(grid: &Grid<T>, coord: (usize, usize)) -> NeighborsIterator<'_, T> {
        NeighborsIterator {
            grid,
            coord,
            direction_i: 0,
            directions: DIRECTION8,
        }
    }

    pub fn distance(from: (usize, usize), to: (usize, usize)) -> u64 {
        (from.0.max(to.0) - from.0.min(to.0) + from.1.max(to.1) - from.1.min(to.1)) as u64
    }

    pub fn a_star_search(
        occupancy_grid: &Grid<bool>,
        start: (usize, usize),
        target: (usize, usize),
    ) -> Option<u64> {
        // let mut came_from = HashMap::new();
        let mut g_score_grid = Grid::init(occupancy_grid.rows(), occupancy_grid.cols(), u64::MAX);
        g_score_grid[start] = 0;
        let mut search_queue: DoublePriorityQueue<(usize, usize), u64> = DoublePriorityQueue::new();
        search_queue.push(start, distance(start, target));
        while !search_queue.is_empty() {
            let (coord, _score) = search_queue.pop_min().unwrap();
            if coord == target {
                break;
            }
            let next_g_score = g_score_grid[coord] + 1;
            for neighbor in neighbors4(&occupancy_grid, coord) {
                if neighbor.is_none() {
                    continue;
                }
                let neighbor = neighbor.unwrap();
                if occupancy_grid[neighbor.coord] {
                    continue;
                }
                if next_g_score < g_score_grid[neighbor.coord] {
                    // came_from.insert(neighbor.coord, coord);
                    let next_f_score = next_g_score + distance(target, neighbor.coord);
                    g_score_grid[neighbor.coord] = next_g_score;
                    search_queue.push(neighbor.coord, next_f_score);
                }
            }
        }
        if g_score_grid[target] != u64::MAX {
            // let mut current = target;
            // let mut path_rev = vec![current];
            // while current != start {
            //     current = *came_from.get(&current).unwrap();
            //     path_rev.push(current);
            // }
            Some(g_score_grid[target])
        } else {
            None
        }
    }
}
