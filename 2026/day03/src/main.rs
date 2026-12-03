use std::{collections::HashSet, io};

fn main() {
    // soln1();
    soln2();
}

fn soln1() {
    let stdin = io::stdin();

    let mut grid = Vec::<Vec<bool>>::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let idx = grid.len();
        grid.push(Vec::new());

        for ch in buffer.trim().chars() {
            grid[idx].push(ch == '#');
        }
    }

    let mut squares = 0;
    for row in 0..grid.len() {
        for left in 0..grid.len() {
            if !grid[row][left] {
                continue;
            }
            for right in left + 1..grid.len() {
                if !grid[row][right] {
                    continue;
                }
                let bottom = row + (right - left);
                if bottom >= grid.len() {
                    continue;
                }

                if grid[bottom][left] && grid[bottom][right] {
                    squares += 1;
                }
            }
        }
    }

    println!("{}", squares);
}

fn soln2() {
    let stdin = io::stdin();

    let mut grid = Vec::<Vec<bool>>::new();
    let mut trees = Vec::<(isize, isize)>::new();

    let mut row = 0_isize;
    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        grid.push(Vec::new());

        let mut col = 0;
        for ch in buffer.trim().chars() {
            for ch in buffer.trim().chars() {
                grid[row.cast_unsigned()].push(ch == '#');
            }

            if ch == '#' {
                trees.push((col, row));
            }
            col += 1;
        }

        row += 1;
    }

    let mut squares = 0;
    for t1 in 0..trees.len() {
        for t2 in t1 + 1..trees.len() {
            let dx = trees[t2].0 - trees[t1].0;
            let dy = trees[t2].1 - trees[t1].1;

            let nx1 = trees[t1].0 - dy;
            let ny1 = trees[t1].1 + dx;

            let nx2 = trees[t2].0 - dy;
            let ny2 = trees[t2].1 + dx;

            let in_range = |x: isize| {
                return x >= 0 && x < grid.len().cast_signed();
            };

            if in_range(nx1)
                && in_range(ny1)
                && in_range(nx2)
                && in_range(ny2)
                && grid[ny1.cast_unsigned()][nx1.cast_unsigned()]
                && grid[ny2.cast_unsigned()][nx2.cast_unsigned()]
            {
                squares += 1;
            }
        }
    }

    println!("{}", squares / 2);
}
