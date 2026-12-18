use std::io;

struct Instruction {
    add: bool,
    x: i64,
    condition: Option<(bool, i64)>,
}

fn soln1(program: &Vec<Instruction>) {
    let mut acc = 2026;

    for ins in program {
        if ins
            .condition
            .is_none_or(|(cmp, cmpv)| if cmp { acc < cmpv } else { acc > cmpv })
        {
            if ins.add {
                acc += ins.x;
            } else {
                acc = ins.x - acc;
            }
        }
    }

    println!("{acc}");
}
fn get_input() -> Vec<Instruction> {
    let stdin = io::stdin();

    let mut instructions = Vec::new();
    loop {
        let mut buf = String::new();
        let _ = stdin.read_line(&mut buf);

        if buf.len() < 2 {
            break;
        }

        let (_, ins) = buf.trim().split_at(6);
        let words = ins.split(' ').collect::<Vec<_>>();

        let add = words[1] == "+";
        let x = if add {
            words[2].parse().unwrap()
        } else {
            words[0].parse().unwrap()
        };
        if words.len() > 3 {
            let cmp = words[5] == "<";
            let cmpv = words[6].parse().unwrap();
            instructions.push(Instruction {
                add,
                x,
                condition: Some((cmp, cmpv)),
            });
        } else {
            instructions.push(Instruction {
                add,
                x,
                condition: None,
            });
        }
    }

    instructions
}

fn main() {
    let instructions = get_input();
    soln1(&instructions);
    // soln2(&instructions);
}
