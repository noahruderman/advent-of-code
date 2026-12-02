use std::{collections::HashMap, io};

fn main() {
    // soln1();
    soln2();
}

fn soln1() {
    let stdin = io::stdin();

    let mut freq = HashMap::<i32,i32>::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let my_int: i32 = (buffer.trim()).parse().unwrap();
        if freq.contains_key(&my_int) {
            freq.insert(my_int, *freq.get(&my_int).unwrap() + 1);
        }
        else {
            freq.insert(my_int, 1);
        }
    }

    let mut freqs = Vec::<(i32,i32)>::new();

    for (v,f) in freq {
        freqs.push((f,v));
    }

    freqs.sort();
    freqs.reverse();

    let ans: i32 = freqs.iter().map(|v| v.1).take(3).reduce(|acc,v| acc*v).unwrap_or(-1);
    println!("{}", ans);
}

fn soln2() {
    let stdin = io::stdin();

    let mut freq = HashMap::<i32,i32>::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let my_int: i32 = (buffer.trim()).parse().unwrap();
        if freq.contains_key(&my_int) {
            freq.insert(my_int, *freq.get(&my_int).unwrap() + 1);
        }
        else {
            freq.insert(my_int, 1);
        }
    }

    let mut freqs = Vec::<(i32,i32)>::new();

    for (v,f) in freq {
        freqs.push((f,v));
    }

    freqs.sort();
    // freqs.reverse();

    let ans: i32 = freqs.iter().map(|v| v.1).take(3).reduce(|acc,v| acc*v).unwrap_or(-1);
    println!("{}", ans);
}
