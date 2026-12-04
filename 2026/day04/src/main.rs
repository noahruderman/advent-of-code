use std::io;

fn main() {
    let data = get_input();
    soln1(&data);
    soln2(&data);
}

fn str_to_vec(s: &str) -> Vec<char> {
    let mut line = Vec::new();
    for ch in s.chars() {
        line.push(ch);
    }
    line
}

fn get_input() -> Vec<Vec<char>> {
    let mut lines = Vec::new();

    let stdin = io::stdin();
    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        lines.push(str_to_vec(buffer.trim()));
    }

    lines
}

fn instruction_count(line: &Vec<char>) -> usize {
    'outer: for r in 1..=line.len() {
        let mut letter = vec!['?'; r];

        for i in 0..line.len() {
            if line[i] == '?' {
                continue;
            }
            if letter[i % r] == '?' {
                letter[i % r] = line[i];
            } else if letter[i % r] != line[i] {
                continue 'outer;
            }
        }

        return r;
    }

    assert!(false);
    0
}

fn soln1(data: &Vec<Vec<char>>) {
    let mut instructions = 0;

    for line in data {
        instructions += instruction_count(line);
    }

    println!("{}", instructions);
}

fn soln2(data: &Vec<Vec<char>>) {
    let instructions = instruction_count(&data.concat());
    println!("{}", instructions);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let tests = vec![
            ("rbgrbgrbgr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (line, expt) in tests {
            assert_eq!(instruction_count(&str_to_vec(line)), expt);
        }
    }

    #[test]
    fn test2() {
        let combined = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(instruction_count(&str_to_vec(combined)), 16);
    }
}
