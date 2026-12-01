use crate::utils::lines_to_vec;

pub fn solve(input: &str, _: bool) -> (String, String) {
    let lines = lines_to_vec(input);
    let inz: i32 = lines[0].parse().expect("invalid input");

    ((inz*10).to_string(), (inz*100).to_string())
}
