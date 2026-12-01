use adventofcode::{DEFAULT_YEAR, solve_fn, utils};
use std::process::ExitCode;

fn main() -> ExitCode {
    let app_opts = utils::get_opts(DEFAULT_YEAR);
    let solve = match solve_fn(app_opts.year, app_opts.day) {
        Ok(solve) => solve,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    };
    let day_input = utils::get_day_input(app_opts.year, app_opts.day);

    let result = solve(&day_input.input, false);
    println!("Result: part1: {} part2: {}", result.0, result.1);
    ExitCode::SUCCESS
}
