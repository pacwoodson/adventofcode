// Pour ajouter un jour : copier day0 en dayN, déclarer `mod dayN;`
// et ajouter `dayN::solve` à SOLVE_FNS (en ajustant la taille).
mod day0;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

/// Index = numéro du jour (0 = modèle).
pub const SOLVE_FNS: [crate::SolveFn; 7] = [
    day0::solve,
    day1::solve,
    day2::solve,
    day3::solve,
    day4::solve,
    day5::solve,
    day6::solve,
];
