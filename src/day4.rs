use std::hint::black_box;
use std::time::{Duration, Instant};

pub fn run(input: &str) {
    benchmark("Part 1", input, solve_part1);
    benchmark("Part 2", input, solve_part2);
}

fn solve_part1(input: &str) -> i64 {
    let barcodes = parse_barcode_input(input);

    let mut total = 0;
    for bars in barcodes {
        let cnt = calculate_instruction(bars);

        total = total + cnt;
    }
    total
}

fn solve_part2(input: &str) -> i64 {
    let barcodes = parse_barcode_input_day2(input);
    calculate_instruction(&barcodes)
}

fn benchmark(label: &str, input: &str, solve: fn(&str) -> i64) {
    const RUNS: usize = 10000;
    let mut durations = Vec::with_capacity(RUNS);
    let mut result = 0;

    for _ in 0..RUNS {
        let start = Instant::now();
        result = black_box(solve(black_box(input)));
        durations.push(start.elapsed());
    }

    durations.sort_unstable();
    let average = durations.iter().sum::<Duration>() / RUNS as u32;
    let median = (durations[RUNS / 2 - 1] + durations[RUNS / 2]) / 2;
    println!(
        "{label}: {result}, average {average:?}, median {median:?} over {RUNS} runs (min {:?}, max {:?})",
        durations[0], durations[RUNS - 1]
    );
}

fn parse_barcode_input(input: &str) -> Vec<&str> {
    input.trim_end_matches(['\r', '\n']).lines().collect()
}

fn parse_barcode_input_day2(input: &str) -> String {
    input.lines().collect()
}

fn calculate_instruction(input: &str) -> i64 {
    assert!(!input.is_empty(), "instruction must not be empty");

    'candidates: for cnt in 1..=input.chars().count() {
        let mut slots: Vec<Option<char>> = vec![None; cnt];

        for (index, ch) in input.chars().enumerate() {
            if ch == '?' {
                continue;
            }

            let slot = index % cnt;

            match slots[slot] {
                None => slots[slot] = Some(ch),
                Some(existing) if existing != ch => continue 'candidates,
                Some(_) => {} // Same character: keep checking.
            }
        }

        return cnt as i64;
    }

    unreachable!("a non-empty instruction always has a valid pattern");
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
    #[should_panic(expected = "instruction must not be empty")]
    fn calc_instruction_rejects_empty_input() {
        calculate_instruction("");
    }
}
