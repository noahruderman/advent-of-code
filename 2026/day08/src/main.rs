use std::io;

fn gen_password(seed: &String, start: usize, length: usize) -> String {
    let mut password: Vec<char> = seed.chars().collect();
    let mut n = 1;
    while password.len() < start + length {
        let mut grown: Vec<char> = password.iter().skip(n - 1).take(n).rev().cloned().collect();

        password.append(&mut grown);
        n += 1;
    }

    password
        .iter()
        .skip(start - 1)
        .take(length)
        .collect::<String>()
}

fn char_at(seed: &Vec<char>, position: usize) -> char {
    if position <= seed.len() {
        return seed[position - 1];
    }

    // seed.len() + n*(n-1)/2 >= position
    // n*(n-1)/2 >= position-seed.len()
    // n*(n-1) >= 2*(position-seed.len())
    // n^2-n >= 2*(position-seed.len())

    // should be ~sqrt(position-seed.len())
    let mut l = 0;
    let mut r = 1e8 as usize;
    while r - l > 1 {
        let m = (l + r) / 2;
        if m * (m - 1) / 2 < position - seed.len() {
            l = m;
        } else {
            r = m;
        }
    }

    let begin = l * (l - 1) / 2 + seed.len();
    let offset = position - begin;
    char_at(seed, l * 2 - offset)
}

fn soln1(inp: &(String, usize, usize)) {
    let password = gen_password(&inp.0, inp.1, inp.2);
    println!("{}", password);
}

fn soln2(inp: &(String, usize, usize)) {
    let t = inp.0.chars().collect();
    let password = (inp.1..inp.1 + inp.2)
        .map(|i| char_at(&t, i + 100000000000000))
        .collect::<String>();
    println!("{}", password);
}

fn main() {
    let info = get_input();
    soln1(&info);
    soln2(&info);
}

fn get_input() -> (String, usize, usize) {
    let stdin = io::stdin();

    let mut buffer = String::new();

    let _ = stdin.read_line(&mut buffer);
    let seed = String::from(buffer.trim().split_once(" ").unwrap().1);

    let _ = stdin.read_line(&mut buffer);
    let start = buffer.trim().rsplit_once(" ").unwrap().1.parse().unwrap();

    let _ = stdin.read_line(&mut buffer);
    let length = buffer.trim().rsplit_once(" ").unwrap().1.parse().unwrap();

    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let password = gen_password(&String::from("abcde"), 60, 8);
        assert_eq!(password, "dceacbed");
    }

    #[test]
    fn test2() {
        let password = (60..60 + 8)
            .map(|i| char_at(&"abcde".chars().collect(), i))
            .collect::<String>();
        assert_eq!(password, "dceacbed");
    }
}
