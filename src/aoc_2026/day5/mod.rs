use std::collections::HashSet;

use crate::{utils::lines_to_vec};

#[derive(Debug, Copy, Clone)]
enum Instruction {
    APPEND,
    MUL,
    DIV,
    REPLACE,
    OCT,
    BKSP,
}

#[derive(Debug, Clone)]
struct Button {
    instruction: Instruction,
    value1: u32,
    value2: u32,
    str: String
}


fn div_rem(a: u32, b: u32) -> (u32, u32) {
    (a/b, a%b)
}

fn int_to_basen_bo(int: u32, base: u32, bijective: bool) -> Vec<u32> {
    let mut left = int;
    let mut basen: Vec<u32> = Vec::new();

    loop {
        let (q, r) = div_rem(left - (if bijective { 1 } else { 0 }), base as u32);
        basen.insert(0, r as u32);
        if q == 0 {
            break;
        }
        left = q;
    }
    basen
}
fn int_to_basen(int: u32, base: u32) -> Vec<u32> {
    int_to_basen_bo(int, base, false)
}
fn int_to_basen_bijective(int: u32, base: u32) -> Vec<u32> {
    int_to_basen_bo(int, base, true)
}

fn buttons_combinations(max_len: u32, available_buttons: &Vec<Button>) -> Vec<Vec<Button>> {
    let mut combs: Vec<Vec<Button>> = Vec::new();
    let voc_size = available_buttons.len();

    let max_combinations: usize = (1..max_len+1).fold(0, |acc, z| acc+voc_size.pow(z));

    for j in 1..max_combinations+1 {
        let basen = int_to_basen_bijective(j as u32, voc_size as u32);
        let buttns: Vec<Button> = basen.iter().map(|idx| available_buttons.get(*idx as usize).unwrap().clone()).collect();
        combs.push(buttns);
    }
    combs
}

fn apply_instruction(v: u32, b: &Button) -> u32 {
    match b.instruction {
        Instruction::APPEND => {
            if v == 0 {
                return b.value1;
            } else {
                let mut v_s = v.to_string();
                v_s.push(b.value1.to_string().chars().nth(0).unwrap());
                return v_s.parse::<u32>().unwrap();
            }
        }
        Instruction::MUL => {
            return v * b.value1;
        }
        Instruction::DIV => {
            return v / b.value1;
        }
        Instruction::REPLACE => {
            return v
                .to_string()
                .replace(&b.value1.to_string(), &b.value2.to_string())
                .parse::<u32>().unwrap();
        }
        Instruction::OCT => {
            int_to_basen(v, 8).iter().fold(0, |acc, &z| acc*10+z)
        }
        Instruction::BKSP => {
            if v == 0 {
                return 0;
            }
            else {
                let v_s = v.to_string();
                if v_s.len() == 1 {
                    return 0;
                } else {
                    return v_s[0..v_s.len()-1].parse::<u32>().unwrap();
                }
            }
        }
    }
}

fn parse_buttons_s(s: &String) -> Vec<Button> {
    let mut b : Vec<Button> = Vec::new();
    let b_s: Vec<&str> = s.split(" ").collect();
    for bb_s in b_s {
        let c: &str = &bb_s[1..bb_s.len()-1];
        // println!("{}", c);
        if c.len() == 1 {
            b.push(Button {
                instruction: Instruction::APPEND,
                value1: c.parse::<u32>().unwrap(),
                value2: 0,
                str: String::from(bb_s),
            })
        } else if c == "bksp" {
            b.push(Button {
                instruction: Instruction::BKSP,
                value1: 0,
                value2: 0,
                str: String::from(bb_s),
            })
        } else if c == "oct" {
            b.push(Button {
                instruction: Instruction::OCT,
                value1: 0,
                value2: 0,
                str: String::from(bb_s),
            })
        } else if c.len() == 2 && c.chars().nth(0).unwrap() == '*' {
            b.push(Button {
                instruction: Instruction::MUL,
                value1: c.chars().nth(1).unwrap().to_digit(10).unwrap(),
                value2: 0,
                str: String::from(bb_s),
            })
        } else if c.len() == 2 && c.chars().nth(0).unwrap() == '/' {
            b.push(Button {
                instruction: Instruction::DIV,
                value1: c.chars().nth(1).unwrap().to_digit(10).unwrap(),
                value2: 0,
                str: String::from(bb_s),
            })
        } else if c.len() == 4 && c.chars().nth(1).unwrap() == '-' && c.chars().nth(2).unwrap() == '>' {
            b.push(Button {
                instruction: Instruction::REPLACE,
                value1: c.chars().nth(0).unwrap().to_digit(10).unwrap(),
                value2: c.chars().nth(3).unwrap().to_digit(10).unwrap(),
                str: String::from(bb_s),
            })
        } else {
            panic!("unknown button");
        }
    }
    b
}

pub fn solve(input: &str, _: bool) -> (String, String) {
    let buttons = parse_buttons_s(lines_to_vec(input).get(0).expect("missing buttons line"));
    let combs = buttons_combinations(3, &buttons);
    // println!("{:?}", buttons);

    let mut pt1_sum = 0;
    let mut values_set = HashSet::new();

    for b_comb in combs {
        let mut v = 0;

        for b in b_comb.iter() {
            v = apply_instruction(v, &b);
        }
        // let bts_str: Vec<String> = b_comb.iter().map(|b| b.str.clone()).collect();
        // println!("{:?} {}", bts_str, v);
        if values_set.contains(&v) {
            continue;
        }
        pt1_sum += v;
        values_set.insert(v);
    }

    // let mut v: u32 = 0;

    // v = apply_instruction(v, &Button {
    //     instruction: Instruction::APPEND,
    //     value1: 1,
    //     value2: 0,
    // });
    // println!("v: {}", v);

    (pt1_sum.to_string(), "".to_string())
}
