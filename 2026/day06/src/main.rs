use std::{collections::HashMap, io};

fn soln1(graph: &mut HashMap<u32, Vec<u32>>) {
    while graph.len() > 1 {
        let edges: Vec<_> = graph
            .iter()
            .filter_map(|(u, vl)| if vl.len() <= 3 { Some(*u) } else { None })
            .collect();

        for u in edges {
            for v in graph.get(&u).unwrap().clone() {
                graph.get_mut(&v).unwrap().retain(|x| *x != u);
            }

            graph.remove(&u);
        }
    }

    assert_eq!(graph.len(), 1);
    let middle = graph.keys().next().unwrap();
    println!("{}", middle);
}

fn soln2(graph: &HashMap<u32, Vec<u32>>) {
    let side_len = graph.len().isqrt();
    let mut grid = vec![vec![0; side_len]; side_len];

    let first = graph.iter().find(|(_, vl)| vl.len() == 2).unwrap();
    grid[0][0] = *first.0;
    grid[0][1] = first.1[0];
    grid[1][0] = first.1[1];

    for diag in 2..(side_len * 2 - 1) {
        // we don't have to check all of these...
        for r in 0..=diag.min(side_len - 1) {
            let c = diag - r;
            // if r > diag - side_len
            if c < side_len {
                print!("({},{}) ", r, c);

                if r == 0 {
                    let x = grid[r][c - 2];
                    grid[r][c] = *graph
                        .get(&grid[r][c - 1])
                        .unwrap()
                        .iter()
                        .find(|&e| graph.get(e).unwrap().len() <= 3 && *e != x)
                        .unwrap();
                } else if c == 0 {
                    let x = grid[r - 2][c];
                    grid[r][c] = *graph
                        .get(&grid[r - 1][c])
                        .unwrap()
                        .iter()
                        .find(|&e| graph.get(e).unwrap().len() <= 3 && *e != x)
                        .unwrap();
                } else {
                    let a = grid[r - 1][c];
                    let b = grid[r][c - 1];
                    let ab = grid[r - 1][c - 1];

                    let mut me = u32::MAX;
                    for &m in graph.get(&a).unwrap() {
                        if graph
                            .get(&b)
                            .unwrap()
                            .iter()
                            .find(|&&e| e == m && e != ab)
                            .is_some()
                        {
                            me = m;
                        }
                    }

                    grid[r][c] = me;
                }
            }
        }
        println!();
    }

    for l in &grid {
        for x in l {
            print!("{} ", x);
        }
        println!();
    }
    println!();

    let mut coords = [(0, 0); 3];
    let mut coord_2026 = (i32::MAX, i32::MAX);
    // let actual_coords = [(11, 20), (10, 22), (12, 20)];
    let actual_coords = [(47,30), (29,59), (56,35)];

    for r in 0..side_len {
        for c in 0..side_len {
            if grid[r][c] <= 3 {
                coords[grid[r][c] as usize - 1] = (c as i32, r as i32);
                println!("{}: {} {}", grid[r][c], r, c);
            }
            else if grid[r][c] == 2026 {
                coord_2026 = (c as i32, r as i32);
                println!("{}: {} {}", grid[r][c], r, c);
            }
        }
    }

    let d2 = (coords[1].0 - coords[0].0, coords[1].1 - coords[0].1);
    let d3 = (coords[2].0 - coords[0].0, coords[2].1 - coords[0].1);
    let d2026 = (coord_2026.0 - coords[0].0, coord_2026.1 - coords[0].1);

    let gd2 = (
        actual_coords[1].0 - actual_coords[0].0,
        actual_coords[1].1 - actual_coords[0].1,
    );
    let gd3 = (
        actual_coords[2].0 - actual_coords[0].0,
        actual_coords[2].1 - actual_coords[0].1,
    );

    println!("actual p2-p1: ({},{})", d2.0, d2.1);
    println!("expect p2-p1: ({},{})", gd2.0, gd2.1);
    println!("actual p3-p1: ({},{})", d3.0, d3.1);
    println!("expect p3-p1: ({},{})", gd3.0, gd3.1);

    println!("p2026-p1: ({},{})", d2026.0, d2026.1);
    println!("2026 new coords: ({},{})", actual_coords[0].0+d2026.0, actual_coords[0].1+d2026.1);
}

fn main() {
    let graph = get_input();
    soln1(&mut graph.clone());
    soln2(&graph);
}

fn get_input() -> HashMap<u32, Vec<u32>> {
    let stdin = io::stdin();

    let mut adj = HashMap::<u32, Vec<u32>>::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let (u_str, v_list) = buffer.trim().split_once("-").unwrap();

        let u: u32 = u_str.parse().unwrap();

        for v in v_list.split(",").map(|x| x.parse::<u32>().unwrap()) {
            match adj.get_mut(&u) {
                Some(l) => {
                    l.push(v);
                }
                None => {
                    adj.insert(u, vec![v]);
                }
            }

            match adj.get_mut(&v) {
                Some(l) => {
                    l.push(u);
                }
                None => {
                    adj.insert(v, vec![u]);
                }
            }
        }
    }

    adj
}
