use std::{collections::HashMap, io};
use itertools::Itertools;

fn main() {
    // soln1();
    soln2();
}

fn soln1() {
    let stdin = io::stdin();

    let mut buffer = String::new();
    let _ = stdin.read_line(&mut buffer);

    let mut idx = HashMap::<char,i32>::new();
    idx.insert('r', 0);
    idx.insert('o', 1);
    idx.insert('y', 2);
    idx.insert('g', 3);
    idx.insert('b', 4);
    idx.insert('v', 5);

    let mut prev = 'r';
    let mut ans = 0;
    for ch in buffer.trim().chars() {
        if ch == prev {
            ans += 6;
        }
        else {
            let d = idx.get(&ch).unwrap() - idx.get(&prev).unwrap();
            ans += (d + 6) % 6;
            prev = ch;
        }
    }

    println!("{}", ans);
}

fn soln2() {
    let stdin = io::stdin();

    let mut buffer = String::new();
    let _ = stdin.read_line(&mut buffer);

    let mut idx = HashMap::<char,i32>::new();
    idx.insert('r', 0);
    idx.insert('o', 1);
    idx.insert('y', 2);
    idx.insert('g', 3);
    idx.insert('b', 4);
    idx.insert('v', 5);

    let mut freq = HashMap::<char,bool>::new();
    freq.insert('r', true);
    freq.insert('o', false);
    freq.insert('y', false);
    freq.insert('g', false);
    freq.insert('b', false);
    freq.insert('v', false);

    let mut ans = 0;
    let mut positions = vec!['r'];

    for ch in buffer.trim().chars() {
        if !freq.get(&ch).unwrap() {
            freq.insert(ch, true);
            positions.push(ch);
        }
        else {
            ans += 6;
        }
    }

    let mut best_perm = 0;
    for perm in positions.iter().permutations(positions.len()) {
        if *perm[0] != 'r' {
            continue
        }

        let mut dists = 0;
        for p in perm.windows(2) {
            let d = idx.get(p[1]).unwrap() - idx.get(&p[0]).unwrap();
            dists += (d + 6) % 6;
        }
        best_perm = best_perm.max(dists);
    }

    println!("{}", ans+best_perm);
}
