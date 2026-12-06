use std::env;
use std::fs;

/// Chemin d'un fichier de données : `data/<année>/day<jour>/<fichier>`.
pub fn day_path(year: usize, day: usize, file: &str) -> String {
    format!("data/{}/day{}/{}", year, day, file)
}

/// Lit un fichier de données, avec un message explicite s'il manque.
pub fn try_read_input(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| {
        format!(
            "Impossible de lire le fichier de données `{}` ({}).",
            path, err
        )
    })
}
/// Lit un fichier de données, avec un message explicite s'il manque.
pub fn file_exists(path: &str) -> bool {
    fs::exists(path).expect("error while checkng if file exists")
}

pub fn read_input(path: &str) -> String {
    try_read_input(path).unwrap_or_else(|err| panic!("\n\n{}\n", err))
}

pub fn lines_to_vec(content: &str) -> Vec<String> {
    content.lines().map(|line| line.to_string()).collect()
}

pub struct DayInput {
    pub input: String,
}

pub fn get_day_input(year: usize, day: usize) -> DayInput {
    DayInput {
        input: read_input(&day_path(year, day, "input")),
    }
}

pub struct AppOpts {
    pub year: usize,
    pub day: usize,
}

/// Arguments : `<jour>` (année par défaut) ou `<année> <jour>`.
pub fn get_opts(default_year: usize) -> AppOpts {
    let args: Vec<usize> = env::args()
        .skip(1)
        .map(|arg| arg.parse().unwrap_or_else(|_| panic!("Argument inconnu : {}", arg)))
        .collect();

    match args.as_slice() {
        [] => AppOpts { year: default_year, day: 1 },
        [day] => AppOpts { year: default_year, day: *day },
        [year, day] => AppOpts { year: *year, day: *day },
        _ => panic!("Usage : cargo run -- [année] <jour>"),
    }
}

pub fn parse_range(s: &str) -> Vec<u64> {
    s
    .split('-')
        .map(|r| {
            r.trim()
                .parse()
                .expect(format!("error parsing range: {}", r).as_str())
        })
        .collect()
}
