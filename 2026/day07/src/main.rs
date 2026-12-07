use std::{collections::HashMap, io};

enum Instruction {
    Coord { x: i32, y: i32 },
    Offset { x: i32, y: i32, reference: String },
    Between { ref1: String, ref2: String },
}

fn find_coords(data: &HashMap<String, Instruction>, loc: &str) -> (i32, i32) {
    match data.get(loc).unwrap() {
        Instruction::Coord { x, y } => (*x, *y),
        Instruction::Offset { x, y, reference } => {
            let c = find_coords(data, reference);
            (c.0 + *x, c.1 + *y)
        }
        Instruction::Between { ref1, ref2 } => {
            let c1 = find_coords(data, ref1);
            let c2 = find_coords(data, ref2);
            ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2)
        }
    }
}

fn soln1(data: &HashMap<String, Instruction>) {
    let coords = find_coords(data, "SHOVEL");
    println!("{},{}", coords.0, coords.1);
}

fn soln2(data: &HashMap<String, Instruction>) {

}

fn main() {
    let map = get_input();
    soln1(&map);
    soln2(&map);
}

fn get_input() -> HashMap<String, Instruction> {
    let stdin = io::stdin();

    let mut instructions = HashMap::new();

    loop {
        let mut buffer = String::new();
        let _ = stdin.read_line(&mut buffer);

        if buffer.len() < 2 {
            break;
        }

        let words: Vec<_> = buffer.trim().split(" ").collect();

        let instr = match words[2] {
            "at" => {
                let (x_str, y_str) = words[3].split_once(",").unwrap();
                let x = x_str.parse().unwrap();
                let y = y_str.parse().unwrap();
                Instruction::Coord { x, y }
            }
            "between" => Instruction::Between {
                ref1: String::from(words[3]),
                ref2: String::from(words[5]),
            },
            _ => {
                let (x_str, y_str) = words[2].split_once(",").unwrap();
                let x = x_str.parse().unwrap();
                let y = y_str.parse().unwrap();
                Instruction::Offset {
                    x,
                    y,
                    reference: String::from(words[4]),
                }
            }
        };
        instructions.insert(String::from(words[0]), instr);
    }

    instructions
}
