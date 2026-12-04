use std::hint::black_box;
use std::time::{Duration, Instant};

pub fn run(input: &str) {
    // Vergelijk beide algoritmen op dezelfde invoer, voor beide puzzeldelen.
    benchmark("Part 1", input, solve_part1);
    benchmark("Part 2", input, solve_part2);
    benchmark("Part 1 (columns)", input, solve_part1_by_columns);
    benchmark("Part 2 (columns)", input, solve_part2_by_columns);
}

fn solve_part1(input: &str) -> i64 {
    // Elke regel is een aparte barcode; tel hun minimale patroonlengtes op.
    let barcodes = parse_barcode_input(input);

    let mut total = 0;
    for bars in barcodes {
        let cnt = calculate_instruction(bars);

        total = total + cnt;
    }
    total
}

fn solve_part2(input: &str) -> i64 {
    // Behandel alle regels samen als een lange barcode.
    let barcodes = parse_barcode_input_day2(input);
    calculate_instruction(&barcodes)
}

fn solve_part1_by_columns(input: &str) -> i64 {
    // map berekent de patroonlengte per barcode; sum telt de uitkomsten op.
    parse_barcode_input(input)
        .into_iter()
        .map(calculate_instruction_by_columns)
        .sum()
}

fn solve_part2_by_columns(input: &str) -> i64 {
    // Dezelfde samengevoegde barcode, maar nu met het kolom-algoritme.
    calculate_instruction_by_columns(&parse_barcode_input_day2(input))
}

fn benchmark(label: &str, input: &str, solve: fn(&str) -> i64) {
    // solve is de functie die we meten; parsing valt binnen de meting.
    const RUNS: usize = 10000;
    let mut durations = Vec::with_capacity(RUNS);
    let mut result = 0;

    for _ in 0..RUNS {
        let start = Instant::now();
        // black_box voorkomt dat de compiler de herhaalde berekening wegoptimaliseert.
        result = black_box(solve(black_box(input)));
        durations.push(start.elapsed());
    }

    // Sorteren valt buiten de meting en maakt minimum, maximum en mediaan bereikbaar.
    durations.sort_unstable();
    let average = durations.iter().sum::<Duration>() / RUNS as u32;
    // Bij een even aantal metingen is de mediaan het gemiddelde van de middelste twee.
    let median = (durations[RUNS / 2 - 1] + durations[RUNS / 2]) / 2;
    println!(
        "{label}: {result}, average {average:?}, median {median:?} over {RUNS} runs (min {:?}, max {:?})",
        durations[0], durations[RUNS - 1]
    );
}

fn parse_barcode_input(input: &str) -> Vec<&str> {
    // &str verwijst naar de originele tekst: we hoeven de regels niet te kopieren.
    input.trim_end_matches(['\r', '\n']).lines().collect()
}

fn parse_barcode_input_day2(input: &str) -> String {
    // lines verwijdert LF/CRLF; collect naar String plakt de regels zonder scheiding.
    input.lines().collect()
}

fn calculate_instruction(input: &str) -> i64 {
    assert!(!input.is_empty(), "instruction must not be empty");

    // Probeer van klein naar groot, inclusief de volledige lengte.
    // Het label laat een conflict vanuit de binnenste loop de volgende lengte proberen.
    'candidates: for cnt in 1..=input.chars().count() {
        // Een slot is een kolom in denkbeeldige rijen van cnt tekens.
        // None: nog onbekend. Some(ch): alle bekende tekens in dit slot moeten ch zijn.
        let mut slots: Vec<Option<char>> = vec![None; cnt];

        for (index, ch) in input.chars().enumerate() {
            // Een wildcard legt geen beperking op, maar behoudt wel zijn positie.
            if ch == '?' {
                continue;
            }

            // Bij cnt = 3 geven indices 0, 3, 6, 9 allemaal slot 0.
            let slot = index % cnt;
            match slots[slot] {
                None => slots[slot] = Some(ch),
                Some(existing) if existing != ch => continue 'candidates,
                Some(_) => {}
            }
        }

        // Geen conflict gevonden: dit is de kleinste geldige patroonlengte.
        return cnt as i64;
    }

    // De volledige lengte werkt altijd: dan bevat ieder slot hoogstens een teken.
    unreachable!("a non-empty instruction always has a valid pattern");
}

fn calculate_instruction_by_columns(input: &str) -> i64 {
    assert!(!input.is_empty(), "instruction must not be empty");
    // Alleen bij ASCII is een byte hetzelfde als een teken.
    assert!(input.is_ascii(), "instruction must contain only ASCII");
    // Rand-wildcards leggen geen beperkingen op. Weglaten verschuift alle slots
    // evenveel, dus de minimale patroonlengte blijft gelijk.
    let bytes = input.trim_matches('?').as_bytes();
    if bytes.is_empty() {
        // Alleen wildcards: kies overal hetzelfde teken, dus patroonlengte 1.
        return 1;
    }

    // De volledige lengte hoeven we niet te testen: die werkt altijd.
    'candidates: for length in 1..bytes.len() {
        // Slot s heeft pas een tweede teken als s + length < bytes.len().
        // Controleer alleen zulke slots: een enkel teken kan nooit conflicteren.
        for slot in 0..length.min(bytes.len() - length) {
            // '?' betekent hier: nog geen bekend teken in deze kolom gezien.
            let mut expected = b'?';
            // Lees kolom voor kolom: bij length = 3 en slot = 0 zijn dat 0, 3, 6, 9.
            // &ch haalt de bytewaarde uit de referentie die iter() oplevert.
            for &ch in bytes[slot..].iter().step_by(length) {
                if ch == b'?' {
                    continue;
                }
                if expected == b'?' {
                    // Het eerste bekende teken bepaalt de verwachting voor deze kolom.
                    expected = ch;
                } else if expected != ch {
                    // Twee verschillende bekende tekens: verwerp de hele kandidaatlengte.
                    continue 'candidates;
                }
            }
        }
        // Alle kolommen kloppen; door de oplopende volgorde is dit de kortste lengte.
        return length as i64;
    }

    // Geen kleinere lengte werkt. De volledige getrimde lengte werkt gegarandeerd.
    bytes.len() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_forest_input() {
        let barcode_input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

        assert_eq!(
            parse_barcode_input(barcode_input),
            vec![
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]
        );
    }

    #[test]
    fn parse_forest_input_day2() {
        let barcode_input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

        assert_eq!(
            parse_barcode_input_day2(barcode_input),
            "rgbrgbrgbr?rvo??v???y??bg?v????b????????"
        );
    }

    #[test]
    fn calc_instruction_1() {
        let barcode_input = "rgbrgbrgbr";

        assert_eq!(calculate_instruction(barcode_input), 3);
    }

    #[test]
    fn calc_instruction_2() {
        let barcode_input = "?rv";

        assert_eq!(calculate_instruction(barcode_input), 2);
    }

    #[test]
    fn calc_instruction_3() {
        let barcode_input = "o??v???y";

        assert_eq!(calculate_instruction(barcode_input), 5);
    }

    #[test]
    fn calc_instruction_4() {
        let barcode_input = "??bg?v??";

        assert_eq!(calculate_instruction(barcode_input), 4);
    }

    #[test]
    fn calc_instruction_5() {
        let barcode_input = "??b?????";

        assert_eq!(calculate_instruction(barcode_input), 1);
    }

    #[test]
    fn calc_instruction_requires_full_length() {
        assert_eq!(calculate_instruction("abc"), 3);
        assert_eq!(calculate_instruction("r?b"), 3);
    }

    #[test]
    fn calc_instruction_preserves_positions_when_skipping_wildcards() {
        assert_eq!(calculate_instruction("?r?v"), 3);
        assert_eq!(calculate_instruction("???"), 1);
        assert_eq!(calculate_instruction("\0?\0"), 1);
    }

    #[test]
    fn columns_match_original_for_all_short_patterns() {
        // Vergelijk alle strings van lengte 1 t/m 7 met tekens r, b en ?.
        // Zo testen we ook combinaties van conflicten en rand-/binnen-wildcards.
        for length in 1..=7u32 {
            for mut encoding in 0..3usize.pow(length) {
                let input: String = (0..length)
                    .map(|_| {
                        // Lees encoding als een getal in basis 3: elk cijfer kiest een teken.
                        let ch = ['r', 'b', '?'][encoding % 3];
                        encoding /= 3;
                        ch
                    })
                    .collect();
                assert_eq!(
                    calculate_instruction_by_columns(&input),
                    calculate_instruction(&input),
                    "{input}"
                );
            }
        }
        assert_eq!(calculate_instruction_by_columns("\0?\0"), 1);
    }

    #[test]
    #[should_panic(expected = "instruction must contain only ASCII")]
    fn columns_reject_non_ascii_input() {
        calculate_instruction_by_columns("\u{e9}");
    }

    #[test]
    #[should_panic(expected = "instruction must not be empty")]
    fn columns_reject_empty_input() {
        calculate_instruction_by_columns("");
    }

    #[test]
    #[should_panic(expected = "instruction must not be empty")]
    fn calc_instruction_rejects_empty_input() {
        calculate_instruction("");
    }
}
