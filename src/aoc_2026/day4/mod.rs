use crate::utils::lines_to_vec;
use std::{cmp, panic};

const ALPHABET: &str = "roygbv";
const JOKER: char = '?';

fn cmp_pattern(barcode_slice: &str, pattern: &str) -> bool {
    if barcode_slice.len() != pattern.len() {
        panic!("unmatched slice and pattern")
    }
    for i in 0..barcode_slice.len() {
        if barcode_slice.chars().nth(i).unwrap() == JOKER {
            continue
        }
        if barcode_slice.chars().nth(i) != pattern.chars().nth(i) {
            return false
        }
    }
    true
}

fn test_pattern(barcode: &String, pattern: &String) -> bool {
    let mut cursor: usize = 0;
    loop {
        if cursor >= barcode.len() {
            return true;
        }
        let space_left = cmp::min(pattern.len(), barcode.len()-cursor);
        if !cmp_pattern(&barcode[cursor..cursor+space_left], &pattern[..space_left]) {
            return false;
        }
        cursor += pattern.len();
    }
}

fn div_rem(a: u32, b: u32) -> (u32, u32) {
    (a/b, a%b)
}

// numeration bijective
fn int_to_pattern(int: u32) -> String {
    let mut left = int;
    let mut pattern = "".to_string();

    loop {
        let (q, r) = div_rem(left - 1, ALPHABET.len() as u32);
        let c: char = ALPHABET.chars().nth(r as usize).expect("letter not found");
        pattern.insert(0, c);
        if q == 0 {
            break;
        }
        left = q;
    }
    pattern
}

pub fn solve(input: &str, _: bool) -> (String, String) {
    let lines = lines_to_vec(input);
    let max_combinations: usize = ALPHABET.len().pow(lines.iter().map(|l| l.len()).max().expect("max not found") as u32);
    println!("max_combinations {}", max_combinations);

    let mut pt1_len_sum = 0;
    let mut max_len = 0;

    for line in lines {
        // Brute force
        let mut brute_id: u32 = 1;
        let min_pattern_size: usize;
        let mut candidate: String;

        loop {
            candidate = int_to_pattern(brute_id);
            if brute_id > max_combinations as u32 {
                println!("line {}, last candidate: {}", line, candidate);
                panic!("bruteforce didn't work");
            }
            // println!("candidate: {}, brute id: {}", candidate, brute_id);
            if test_pattern(&line, &candidate) {
                // println!("pattern found: {}", candidate);
                min_pattern_size = candidate.len();
                max_len = cmp::max(max_len, min_pattern_size);
                break;
            }
            brute_id+=1;
        }
        pt1_len_sum += min_pattern_size;
    }
    println!("max_len {}", max_len);


    ((pt1_len_sum).to_string(), "".to_string())
}
