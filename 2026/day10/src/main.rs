use std::{
    collections::{HashSet, VecDeque},
    io,
};

type Grid = Vec<Vec<char>>;

fn min_moves(grid: &Grid, row: usize, col: usize) -> u64 {
    let mut bfs = VecDeque::new();
    let mut visited = HashSet::new();
    bfs.push_back((row, col));

    for i in 0.. {
        for _ in 0..bfs.len() {
            let (y, x) = bfs.pop_front().unwrap();
            if grid[y][x] == 'S' {
                return i;
            }
            if grid[y][x] == '#' {
                continue;
            }
            if visited.contains(&(y, x)) {
                continue;
            }
            visited.insert((y, x));

            bfs.push_back((y + 1, x));
            bfs.push_back((y - 1, x));
            bfs.push_back((y, x + 1));
            bfs.push_back((y, x - 1));
        }
    }

    unreachable!()
}

fn move_robots(
    grid: &Grid,
    robots: &Vec<(usize, usize)>,
    mx: bool,
    inc: bool,
) -> Vec<(usize, usize)> {
    robots
        .iter()
        .map(|pos| {
            let mut ny = pos.0;
            let mut nx = pos.1;
            if mx {
                if inc {
                    nx += 1;
                } else {
                    nx -= 1;
                }
            } else {
                if inc {
                    ny += 1;
                } else {
                    ny -= 1;
                }
            }

            if grid[ny][nx] != '#' { (ny, nx) } else { *pos }
        })
        .collect()
}

fn min_moves_together(grid: &Grid, robots: Vec<(usize, usize)>) -> u64 {
    let mut bfs = VecDeque::new();
    let mut visited = HashSet::new();
    bfs.push_back(robots);

    for i in 0.. {
        for _ in 0..bfs.len() {
            let robots = bfs.pop_front().unwrap();
            if robots.iter().all(|(ry, rx)| grid[*ry][*rx] == 'S') {
                return i;
            }
            if visited.contains(&robots) {
                continue;
            }
            visited.insert(robots.clone());

            bfs.push_back(move_robots(grid, &robots, true, true));
            bfs.push_back(move_robots(grid, &robots, true, false));
            bfs.push_back(move_robots(grid, &robots, false, true));
            bfs.push_back(move_robots(grid, &robots, false, false));
        }
    }

    unreachable!()
}
fn soln1(grids: &Vec<Grid>) {
    let mut ans = 1;
    for grid in grids {
        let mut sum = 0;
        // in the sample and real input, robots always start in row 1
        for col in 0..grid[1].len() {
            if grid[1][col] == '@' {
                sum += min_moves(grid, 1, col)
            }
        }
        ans *= sum;
    }

    println!("{ans}");
}
fn soln2(grids: &Vec<Grid>) {
    let mut ans = 1;
    for grid in grids {
        print!("> ");
        let mut robots = Vec::new();
        for col in 0..grid[1].len() {
            if grid[1][col] == '@' {
                robots.push((1, col));
            }
        }
        let moves = min_moves_together(grid, robots);
        println!("{moves}");
        ans *= moves;
    }

    println!("{ans}");
}
fn get_input() -> Vec<Grid> {
    let stdin = io::stdin();

    let mut grids = Vec::new();
    let mut grid = Vec::new();
    for line in stdin.lines() {
        let l = line.unwrap();
        if l.is_empty() {
            grids.push(grid.clone());
            grid.clear();
        } else {
            grid.push(l.chars().collect());
        }
    }

    grids
}

fn main() {
    let grids = get_input();
    soln1(&grids);
    soln2(&grids)
}
