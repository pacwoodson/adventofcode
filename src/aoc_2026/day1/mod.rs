use crate::utils::lines_to_vec;
use std::collections::HashMap;
use std::cmp::Reverse;

pub fn solve(input: &str, _: bool) -> (String, String) {
    let ids: Vec<u32> = lines_to_vec(input).iter().map(|x| x.parse().expect("invalid input")).collect();

    let mut count_per_id: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        *count_per_id.entry(id).or_default() += 1;
    }

    let mut paires_sorted: Vec<(u32, u32)> = count_per_id.into_iter().collect();
    paires_sorted.sort_by_key(|a| Reverse(a.1));

    let three_most_mul: u32 = paires_sorted.iter().take(3).map(|x| x.0).product();
    let three_least_mul: u32 = paires_sorted.iter().rev().take(3).map(|x| x.0).product();

    (three_most_mul.to_string(), three_least_mul.to_string())
}
