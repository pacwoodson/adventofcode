pub mod aoc_2024;
pub mod aoc_2025;
pub mod aoc_2026;
pub mod utils;

pub type SolveFn = fn(&str, bool) -> (String, String);

/// Années disponibles, avec leurs fonctions de résolution (index = numéro du jour, 0 = modèle).
pub const YEARS: [(usize, &[SolveFn]); 3] = [
    (2024, &aoc_2024::SOLVE_FNS),
    (2025, &aoc_2025::SOLVE_FNS),
    (2026, &aoc_2026::SOLVE_FNS),
];

/// Année utilisée quand seul le jour est passé en argument.
pub const DEFAULT_YEAR: usize = 2026;

pub fn solve_fns_for(year: usize) -> Result<&'static [SolveFn], String> {
    YEARS
        .iter()
        .find(|(y, _)| *y == year)
        .map(|(_, fns)| *fns)
        .ok_or_else(|| {
            let known: Vec<String> = YEARS.iter().map(|(y, _)| y.to_string()).collect();
            format!("Année {} inconnue (années disponibles : {})", year, known.join(", "))
        })
}

pub fn solve_fn(year: usize, day: usize) -> Result<SolveFn, String> {
    let fns = solve_fns_for(year)?;
    fns.get(day).copied().ok_or_else(|| {
        format!(
            "Jour {} non implémenté pour {} (jours disponibles : 0..={})",
            day,
            year,
            fns.len() - 1
        )
    })
}
