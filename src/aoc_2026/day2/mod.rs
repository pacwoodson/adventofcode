use crate::utils::lines_to_vec;

const NCOLORS: u32 = 6;

fn color_to_index(color: char) -> u32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color")
    }
}

fn distance_to_next(current: u32, next: u32) -> u32 {
    if current < next {
        next - current
    } else {
        NCOLORS - (current - next)
    }
}

pub fn solve(input: &str, _: bool) -> (String, String) {
    let lines = lines_to_vec(input);
    let path: Vec<u32> = lines[0].chars().map(color_to_index).collect();

    // PT 1
    let mut position_pt1 = 0;
    for next_color in path.iter() {
        let current_color = position_pt1 % NCOLORS;
        position_pt1 += distance_to_next(current_color, *next_color);
    }

    // PT 2
    let mut position_pt2 = 0;
    let mut available_colors = path.clone();

    for _ in 0..available_colors.len() {
        let current_color = position_pt2 % NCOLORS;
        let (best_idx, best_color) = available_colors.iter().enumerate().max_by_key(|(_, c)| distance_to_next(current_color, **c)).expect("best not found");
        let best_dist = distance_to_next(current_color, *best_color);
        available_colors.remove(best_idx);
        position_pt2 += best_dist;
    }

    (position_pt1.to_string(), position_pt2.to_string())
}
