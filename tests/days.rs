//! Tests des jours : `cargo test -- [année] [jour]` (voir README).

use adventofcode::{DEFAULT_YEAR, SolveFn, YEARS, solve_fn, solve_fns_for, utils};
use std::process::ExitCode;
use std::fs;

fn main() -> ExitCode {
    // On ignore les options de cargo (--nocapture…). Un filtre non numérique vise les tests unitaires.
    let args: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
    let Ok(nums) = args.iter().map(|a| a.parse()).collect::<Result<Vec<usize>, _>>() else {
        return ExitCode::SUCCESS;
    };

    let days = match select_days(&nums) {
        Ok(days) => days,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    };

    println!("\n========== Tests des jours ==========\n");
    let mut failures = 0;
    for &(year, day, solve) in &days {
        match check_day(year, day, solve) {
            Ok(()) => println!("✅ {} jour {}", year, day),
            Err(err) => {
                failures += 1;
                println!("❌ {} jour {} : {}", year, day, err);
            }
        }
    }
    println!();
    if failures == 0 {
        println!("✅ Tests des jours OK : {} jour(s) passé(s)", days.len());
        ExitCode::SUCCESS
    } else {
        println!("❌ Tests des jours en échec : {} sur {} jour(s)", failures, days.len());
        ExitCode::FAILURE
    }
}

/// Pas d'argument : tout. Un argument : une année (≥ 2015) ou un jour de l'année par défaut.
fn select_days(nums: &[usize]) -> Result<Vec<(usize, usize, SolveFn)>, String> {
    let (years, day) = match nums {
        [] => (YEARS.iter().map(|(y, _)| *y).collect(), None),
        [year] if *year >= 2015 => (vec![*year], None),
        [day] => (vec![DEFAULT_YEAR], Some(*day)),
        [year, day] => (vec![*year], Some(*day)),
        _ => return Err("Usage : cargo test -- [année] [jour]".to_string()),
    };
    let mut days = vec![];
    for year in years {
        match day {
            Some(day) => days.push((year, day, solve_fn(year, day)?)),
            None => days.extend(solve_fns_for(year)?.iter().enumerate().map(|(d, f)| (year, d, *f))),
        }
    }
    Ok(days)
}

fn try_solve(input: &str, expected: (&str, &str), solve: SolveFn, fixture: &str) -> Result<(), String> {
    let result = solve(&input, true);

    if expected.0 != "" && result.0 != *(expected.0) {
        return Err(format!("Fixture {} Part 1 invalide. Result: {} Expected: {}", fixture, result.0, expected.0));
    }
    if expected.1 != "" && result.1 != *(expected.1) {
        return Err(format!("Fixture {} Part 2 invalide. Result: {} Expected: {}", fixture, result.1, expected.1));
    }

    Ok(())
}

/// Vérifie l'exemple (lignes 1-2 de `input_test_result`), puis l'entrée réelle (lignes 3-4).
fn check_day(year: usize, day: usize, solve: SolveFn) -> Result<(), String> {
    let read = |file| utils::try_read_input(&utils::day_path(year, day, file));

    let fixture_path = utils::day_path(year, day, "fixtures");
    if utils::file_exists(&fixture_path) {
        let read_dir_l = fs::read_dir(&fixture_path).unwrap();
        let mut paths: Vec<String> = read_dir_l.map(|r| r.unwrap().path().into_string().expect("err")).collect();
        paths.sort();
        for fixture_folder in paths {
            // println!("\n{}", fixture_folder);
            let input = utils::try_read_input(&format!("{}/input", &fixture_folder)).expect("fixture input not found");
            let output = utils::try_read_input(&format!("{}/output", &fixture_folder)).expect("fixture output not found");
            let expected = utils::lines_to_vec(&output);
            let res = try_solve(input.as_str(), (expected.get(0).map(|s| s.as_str()).unwrap_or(""), expected.get(1).map(|s| s.as_str()).unwrap_or("")), solve, &fixture_folder);
            if res.is_err() {
                return res;
            }
        }
    } else {
        let expected = utils::lines_to_vec(&read("input_test_result")?);

        let (part1, part2) = solve(&read("input_test")?, true);
        let mut got = vec![part1, part2];
        if expected.len() > 2 {
            let (part1, part2) = solve(&read("input")?, false);
            got.extend([part1, part2]);
        }

        for (i, (got, exp)) in got.iter().zip(&expected).enumerate() {
            if got != exp {
                return Err(format!("ligne {} de input_test_result : obtenu `{}`, attendu `{}`", i + 1, got, exp));
            }
        }
    }

    Ok(())
}
