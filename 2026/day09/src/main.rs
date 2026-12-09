use std::io;

fn print_grid(grid: &Vec<Vec<char>>) {
    for l in grid {
        for x in l {
            print!("{x}");
        }
        println!();
    }
}

fn print_time(grid: &Vec<Vec<char>>) -> u64 {
    grid.iter().enumerate().fold(0, |acc, (r, line)| {
        acc + {
            line.iter().enumerate().fold(0, |acc, (c, ch)| {
                acc + match ch {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    '.' | '#' => 0,
                    _ => panic!(),
                } * (1 + r + c * 1000)
            })
        }
    }) as u64
}

fn deduce_traces(grid: &mut Vec<Vec<char>>) {
    let mut added = true;
    while added {
        added = false;

        for i in 0..grid.len() {
            for j in 0..grid.len() {
                if grid[i][j] != '.' {
                    continue;
                }
                let mut must_connections = 0;
                let mut must_up = false;
                let mut must_down = false;
                let mut must_left = false;
                let mut must_right = false;

                if i + 1 < grid.len() {
                    let ch = grid[i + 1][j];
                    if ch == 'L' || ch == 'J' || ch == '|' {
                        must_connections += 1;
                        must_down = true;
                    }
                }
                if i >= 1 {
                    let ch = grid[i - 1][j];
                    if ch == 'F' || ch == '7' || ch == '|' {
                        must_connections += 1;
                        must_up = true;
                    }
                }
                if j + 1 < grid[0].len() {
                    let ch = grid[i][j + 1];
                    if ch == '7' || ch == 'J' || ch == '-' {
                        must_connections += 1;
                        must_right = true;
                    }
                }
                if j >= 1 {
                    let ch = grid[i][j - 1];
                    if ch == 'F' || ch == 'L' || ch == '-' {
                        must_connections += 1;
                        must_left = true;
                    }
                }

                assert!(must_connections <= 2);

                if must_connections == 2 {
                    grid[i][j] = if must_down && must_up {
                        '|'
                    } else if must_left && must_right {
                        '-'
                    } else if must_down && must_right {
                        'F'
                    } else if must_down && must_left {
                        '7'
                    } else if must_up && must_left {
                        'J'
                    } else {
                        // must_up && must_right
                        'L'
                    };
                    added = true;
                    continue;
                }

                // then check for possible connections
                let mut possible_connections = 0;
                let mut possible_up = false;
                let mut possible_down = false;
                let mut possible_left = false;
                let mut possible_right = false;

                if i + 1 < grid.len() {
                    let ch = grid[i + 1][j];
                    if ch == 'L' || ch == 'J' || ch == '|' || ch == '.' {
                        possible_connections += 1;
                        possible_down = true;
                    }
                }
                if i >= 1 {
                    let ch = grid[i - 1][j];
                    if ch == 'F' || ch == '7' || ch == '|' || ch == '.' {
                        possible_connections += 1;
                        possible_up = true;
                    }
                }
                if j + 1 < grid[0].len() {
                    let ch = grid[i][j + 1];
                    if ch == '7' || ch == 'J' || ch == '-' || ch == '.' {
                        possible_connections += 1;
                        possible_right = true;
                    }
                }
                if j >= 1 {
                    let ch = grid[i][j - 1];
                    if ch == 'F' || ch == 'L' || ch == '-' || ch == '.' {
                        possible_connections += 1;
                        possible_left = true;
                    }
                }

                assert!(possible_connections >= 2);
                if possible_connections == 2 {
                    grid[i][j] = if possible_down && possible_up {
                        '|'
                    } else if possible_left && possible_right {
                        '-'
                    } else if possible_down && possible_right {
                        'F'
                    } else if possible_down && possible_left {
                        '7'
                    } else if possible_up && possible_left {
                        'J'
                    } else {
                        // possible_up && possible_right
                        'L'
                    };
                    added = true;
                    continue;
                }
            }
        }
    }
}

fn soln1(grid: &mut Vec<Vec<char>>) {
    deduce_traces(grid);
    println!("{}", print_time(&grid));
}

fn soln2(grid: &mut Vec<Vec<char>>) {

    print_grid(&grid);
    println!("{}", print_time(&grid));
}

fn main() {
    let mut grid = get_input();
    soln1(&mut grid);
    soln2(&mut grid);
}

fn get_input() -> Vec<Vec<char>> {
    let stdin = io::stdin();
    let mut grid = Vec::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let line = buffer.trim().chars().collect();
        grid.push(line);
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let grid = vec!["F-7", "|#|", "L-J"]
            .iter()
            .map(|s| s.chars().collect())
            .collect();
        let score = print_time(&grid);
        assert_eq!(score, 50104);
    }
}
