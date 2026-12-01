# Advent of Code

Solutions en Rust de l'[Advent of Code](https://adventofcode.com), rangées par année.

## Lancer

```sh
cargo run -- 2025 5    # jour 5 de 2025
cargo run -- 5         # jour 5 de l'année par défaut (DEFAULT_YEAR dans src/lib.rs)

cargo test             # tous les jours de toutes les années, plus les tests unitaires
cargo test -- 2025     # tous les jours de 2025
cargo test -- 2025 5   # jour 5 de 2025
cargo test -- 5        # jour 5 de l'année par défaut
```

Les tests des jours sont dans `tests/days.rs` : ils affichent ✅ ou ❌ pour chaque jour, avec la
raison de l'échec (fichier manquant, réponse différente, panic). Un argument seul à partir de
2015 est une année ; en dessous, c'est un jour. Un filtre non numérique
(ex. `cargo test test_reverse`) ne lance que les tests unitaires correspondants.

## Données d'entrée

Les données ne sont pas commitées (voir `data/.gitignore`), sauf les modèles `data/<année>/day0/`.
Il faut les récupérer sur le site et les ranger ainsi :

```
data/
└── 2025/
    └── day1/
        ├── input
        ├── input_test
        └── input_test_result
```

| Fichier             | Contenu                                                                                         | Où le trouver                                                                                   |
| ------------------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `input`             | L'entrée personnelle du puzzle                                                                  | `https://adventofcode.com/<année>/day/<jour>/input` (il faut être connecté, elle est propre à chaque compte) |
| `input_test`        | L'exemple donné dans l'énoncé                                                                   | Page de l'énoncé : `https://adventofcode.com/<année>/day/<jour>`                                |
| `input_test_result` | Les réponses attendues, une par ligne (voir ci-dessous)                                         | Énoncé pour l'exemple, réponses validées sur le site pour l'entrée réelle                       |

`input_test_result` contient 2 à 4 lignes :

1. réponse de la partie 1 sur l'exemple ;
2. réponse de la partie 2 sur l'exemple ;
3. *(optionnel)* réponse de la partie 1 sur `input` ;
4. *(optionnel)* réponse de la partie 2 sur `input`.

Avec seulement les deux premières lignes, `cargo test` ne vérifie que l'exemple. Avec 3 ou 4
lignes, il lance aussi la résolution sur l'entrée réelle et compare le résultat.

Tant que la partie 2 n'est pas résolue, mettre en ligne 2 ce que renvoie la solution
(par exemple `0`).

## Ajouter un jour

1. Copier `src/aoc_<année>/day0` en `src/aoc_<année>/day<N>`.
2. Dans `src/aoc_<année>/mod.rs`, déclarer `mod day<N>;` et ajouter `day<N>::solve` à
   `SOLVE_FNS` (en ajustant la taille du tableau). L'index du tableau est le numéro du jour :
   `day0` est en position 0.
3. Créer `data/<année>/day<N>/` avec les trois fichiers ci-dessus.

## Ajouter une année

1. Créer `src/aoc_<année>/mod.rs` avec son `SOLVE_FNS` (sur le modèle de
   `src/aoc_2026/mod.rs`).
2. Dans `src/lib.rs`, déclarer `pub mod aoc_<année>;`, l'ajouter à `YEARS` et mettre à jour
   `DEFAULT_YEAR` si besoin.
