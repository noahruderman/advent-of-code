use std::{collections::HashSet, io};

enum Button {
    Append { a: u32 },
    Multiply { a: u32 },
    Divide { a: u32 },
    Replace { a: u32, b: u32 },
    ToOctal,
    Backspace,
}

fn main() {
    let data = get_input();
    soln1(&data);
    soln2(&data);
}

fn get_input() -> Vec<Button> {
    let mut buttons = Vec::new();

    let stdin = io::stdin();
    let mut buffer = String::new();
    let _ = stdin.read_line(&mut buffer);

    for splt in buffer.trim().split(' ') {
        let mut s = splt.replace("[", "");
        s = s.replace("]", "");
        println!("{}", s);

        if s == "oct" {
            buttons.push(Button::ToOctal);
        } else if s == "bksp" {
            buttons.push(Button::Backspace);
        } else if s.starts_with("*") {
            let a_str = s.trim_start_matches("*");
            let a = a_str.parse().unwrap();
            buttons.push(Button::Multiply { a });
        } else if s.starts_with("/") {
            let a_str = s.trim_start_matches("/");
            let a = a_str.parse().unwrap();
            buttons.push(Button::Divide { a });
        } else if s.contains("->") {
            let (a_str, b_str) = s.split_once("->").unwrap();
            let a = a_str.parse().unwrap();
            let b = b_str.parse().unwrap();
            buttons.push(Button::Replace { a, b });
        } else {
            let a = s.parse().unwrap();
            buttons.push(Button::Append { a });
        }
    }

    buttons
}

fn search(data: &Vec<Button>, iters: u32, value: u32, reached: &mut HashSet<u32>) {
    reached.insert(value);
    if iters == 3 {
        return;
    }

    for button in data {
        let new_value = match button {
            Button::Append { a } => value * 10 + a,
            Button::Multiply { a } => value * a,
            Button::Divide { a } => value / a,
            Button::Replace { a, b } => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::ToOctal => {
                if value == 0 {
                    0
                } else {
                    let mut x = value;
                    let mut oct_str = Vec::new();
                    while x > 0 {
                        oct_str.push(char::from_digit(x % 8, 8).unwrap());
                        x /= 8
                    }

                    oct_str.iter().rev().collect::<String>().parse().unwrap()
                }
            }
            Button::Backspace => value / 10,
        };
        search(data, iters + 1, new_value, reached);
    }
}

fn soln1(data: &Vec<Button>) {
    let mut reachable = HashSet::new();
    search(data, 0, 0, &mut reachable);
    println!("{}", reachable.iter().sum::<u32>());
}

fn search2(data: &Vec<Button>, value: u32, reached: &mut HashSet<u32>) {
    if reached.contains(&value) {
        return;
    }
    reached.insert(value);

    for button in data {
        let new_value = match button {
            Button::Append { a } => value * 10 + a,
            Button::Multiply { a } => value * a,
            Button::Divide { a } => value / a,
            Button::Replace { a, b } => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::ToOctal => {
                if value == 0 {
                    0
                } else {
                    let mut x = value;
                    let mut oct_str = Vec::new();
                    while x > 0 {
                        oct_str.push(char::from_digit(x % 8, 8).unwrap());
                        x /= 8
                    }

                    oct_str.iter().rev().collect::<String>().parse().unwrap()
                }
            }
            Button::Backspace => value / 10,
        };
        if new_value <= 9999 {
            search2(data, new_value, reached);
        }
    }
}

fn soln2(data: &Vec<Button>) {
    let mut reachable = HashSet::new();
    search2(data, 0, &mut reachable);
    println!("{}", reachable.iter().sum::<u32>());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_octal(value: u32) -> u32 {
        let mut x = value;
        let mut oct_str = Vec::new();
        while x > 0 {
            oct_str.push(char::from_digit(x % 8, 8).unwrap());
            x /= 8
        }

        oct_str.iter().rev().collect::<String>().parse().unwrap()
    }

    #[test]
    fn test1() {
        assert_eq!(to_octal(123), 173);
        assert_eq!(to_octal(173), 255);

        let buttons = vec![
            Button::Append { a: 9 },
            Button::Multiply { a: 9 },
            Button::Divide { a: 2 },
            Button::Replace { a: 1, b: 9 },
            Button::ToOctal,
            Button::Backspace,
        ];
        let mut reachable = HashSet::new();
        search(&buttons, 0, 0, &mut reachable);
        assert_eq!(reachable.iter().sum::<u32>(), 4268);
    }

    // #[test]
    // fn test2() {
    //     let buttons = vec![
    //         Button::Append { a: 9 },
    //         Button::Multiply { a: 9 },
    //         Button::Divide { a: 2 },
    //         Button::Replace { a: 1, b: 9 },
    //         Button::ToOctal,
    //         Button::Backspace,
    //     ];
    //     let mut reachable = HashSet::new();
    //     search2(&buttons, 0, &mut reachable);
    //     assert_eq!(reachable.iter().sum::<u32>(), 35332647);
    // }
}
