use crate::utils::lines_to_vec;
use std::cmp;
use std::collections::HashSet;

type Coord = (i32, i32);

fn add(a: Coord, b: Coord) -> Coord {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Coord, b: Coord) -> Coord {
    (a.0 - b.0, a.1 - b.1)
}

pub fn solve(input: &str, _: bool) -> (String, String) {
    let lines = lines_to_vec(input);
    let size_x = lines.get(0).expect("Missng first line").len();
    let size_y = lines.len();

    let tree_set: HashSet<Coord> = lines
        .iter()
        .enumerate()
        .flat_map(|(r, line)|
            line
                .chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(move |(c, _)| (r as i32, c as i32))
        )
        .collect();

    let mut n_squares_pt1 = 0;
    for x in 0..size_x as i32-1 {
        for y in 0..size_y as i32 -1 {
            if tree_set.contains(&(x, y)) {
                for square_size in 1..cmp::min(size_x as i32 -x, size_y as i32 - y) {
                    if tree_set.contains(&(x + square_size as i32, y+square_size as i32)) &&
                    tree_set.contains(&(x, y+square_size as i32)) &&
                    tree_set.contains(&(x + square_size as i32, y))
                    {
                        n_squares_pt1 += 1;
                    }
                }
            }
        }
    }

    // PT 2

    let mut n_squares_pt2 = 0;

    for tree_o in tree_set.iter() {
        for tree_a in tree_set.difference(&HashSet::from([*tree_o])) {
            let v: Coord = sub(*tree_a, *tree_o);
            let w: Coord = (-v.1, v.0);
            let tree_c = add(*tree_o, w);
            let tree_d = add(*tree_a, w);
            if tree_set.contains(&tree_c) && tree_set.contains(&tree_d) {
                n_squares_pt2 += 1;
            }
        }
    }
    n_squares_pt2 /= 4;

    (n_squares_pt1.to_string(), n_squares_pt2.to_string())
}
