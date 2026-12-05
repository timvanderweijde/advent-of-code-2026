use std::collections::{HashSet, VecDeque};

pub fn run(input: &str) {
    let buttons = parse_microwave_input(input);
    let sum = sum_reachable_values(&buttons);
    println!("Part 1: {sum}");
    let part2: i64 = reachable_values_part2(&buttons).iter().sum();
    println!("Part 2: {part2}");
}

fn parse_microwave_input(input: &str) -> Vec<&str> {
    input.split_whitespace().collect()
}

fn button_press_sequences<'a>(buttons: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut sequences = vec![vec![]];

    for &first in buttons {
        sequences.push(vec![first]);
        for &second in buttons {
            sequences.push(vec![first, second]);
            for &third in buttons {
                sequences.push(vec![first, second, third]);
            }
        }
    }

    sequences
}

fn sum_reachable_values(buttons: &[&str]) -> i64 {
    let mut results = HashSet::new();

    for sequence in button_press_sequences(buttons) {
        let mut display = 0;
        for button in sequence {
            display = press_button(display, button);
        }
        results.insert(display);
    }

    results.into_iter().sum()
}

fn reachable_values_part2(buttons: &[&str]) -> HashSet<i64> {
    let mut visited = HashSet::from([0]);
    let mut pending = VecDeque::from([0]);

    while let Some(display) = pending.pop_front() {
        for &button in buttons {
            let next = press_button(display, button);
            if next <= 9999 && visited.insert(next) {
                pending.push_back(next);
            }
        }
    }

    visited
}

fn press_button(display: i64, button: &str) -> i64 {
    let content = button
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .expect("button must be enclosed in brackets");

    let parse_number = |text: &str| text.parse::<i64>().expect("button must contain a number");

    if content == "bksp" {
        parse_backspace_button(display)
    } else if content == "oct" {
        pars_oct_button(display)
    } else if let Some(number) = content.strip_prefix('*') {
        parse_multiply_button(display, parse_number(number))
    } else if let Some(number) = content.strip_prefix('/') {
        parse_divide_button(display, parse_number(number))
    } else if let Some((from, to)) = content.split_once("->") {
        let from_number = parse_number(from);
        let to_number = parse_number(to);
        if from.len() == 1 && to.len() == 1 {
            parse_replacement_button(display, from_number, to_number)
        } else {
            display.to_string().replace(from, to).parse().expect("replacement must fit in i64")
        }
    } else {
        parse_number(content);
        let mut result = display;
        for digit in content.chars() {
            let digit = digit.to_digit(10).expect("button must contain digits");
            let digit = i64::from(digit);
            result = parse_normal_button(result, digit);
        }
        result
    }
}

fn parse_normal_button(input: i64, button: i64) -> i64 {
    return input * 10 + button;
}

fn parse_multiply_button(input: i64, button: i64) -> i64 {
    return input * button;
}

fn parse_divide_button(input: i64, button: i64) -> i64 {
    return input / button;
}

fn parse_backspace_button(input: i64) -> i64 {
    return input/10;
}

fn parse_replacement_button(input: i64, from: i64, to: i64) -> i64 {
    let mut digits = i64to_vec(input);


    for index in 0..digits.len()  {
        if digits[index] == from {
            digits[index] = to;
        }
    }

    let back = vec_to_i64(digits);
    return back;
}

fn i64to_vec(input: i64) -> Vec<i64>{

    let mut digits : Vec<i64> = vec![];
    let mut remaining: i64 = input;

    if remaining < 10 { return vec![remaining]};

    while remaining > 0 {
        let last_digit = remaining % 10; 
        digits.push(last_digit);

        remaining = remaining / 10;
    }

    digits.reverse();
    return digits;
}

fn vec_to_i64(input: Vec<i64>) -> i64{

    let mut result: i64 = 0;

    for index in 0..input.len() {
        let exponent = (input.len() - index - 1) as u32;
        result = result + input[index] * 10_i64.pow(exponent); 
    }

    return result;
}

fn pars_oct_button(input: i64) -> i64 {
    let mut remaining = input;
    let mut digits = Vec::new();

    while remaining > 0 {
        digits.push(remaining % 8);
        remaining /= 8;
    }

    digits.reverse();
    vec_to_i64(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_microwave_input() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(
            super::parse_microwave_input(input),
            vec!["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"]
        );
        assert_eq!(
            super::parse_microwave_input(" [2]\r\n\t[oct] "),
            vec!["[2]", "[oct]"]
        );
    }

    #[test]
    fn button_press_sequences_include_zero_to_three_presses() {
        let sequences = button_press_sequences(&["[9]", "[/2]"]);

        assert_eq!(sequences.len(), 15);
        assert!(sequences.contains(&vec![]));
        assert!(sequences.contains(&vec!["[9]"]));
        assert!(sequences.contains(&vec!["[9]", "[/2]"]));
        assert!(sequences.contains(&vec!["[/2]", "[9]"]));
        assert!(sequences.contains(&vec!["[9]", "[9]", "[9]"]));
        assert!(sequences.iter().all(|sequence| sequence.len() <= 3));
    }

    #[test]
    fn button_press_sequences_without_buttons() {
        assert_eq!(button_press_sequences(&[]), vec![Vec::<&str>::new()]);
    }

    #[test]
    fn example_reachable_values_sum() {
        let buttons = super::parse_microwave_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(sum_reachable_values(&buttons), 4268);
    }

    #[test]
    fn example_part2_reachable_values_sum() {
        let buttons = super::parse_microwave_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(reachable_values_part2(&buttons).iter().sum::<i64>(), 35332647);
    }

    #[test]
    fn part2_limits_display_to_four_digits() {
        let values = reachable_values_part2(&["[9]"]);
        assert_eq!(values, HashSet::from([0, 9, 99, 999, 9999]));
    }

    #[test]
    fn press_button_supports_multiple_digits() {
        assert_eq!(press_button(3, "[12]"), 312);
        assert_eq!(press_button(12312, "[12->4]"), 434);
        assert_eq!(press_button(101, "[1->0]"), 0);
    }

    #[test]
    fn parse_normal_button_values() {
        assert_eq!(parse_normal_button(0, 0), 0);
        assert_eq!(parse_normal_button(0, 1), 1);
        assert_eq!(parse_normal_button(12, 3), 123);
        assert_eq!(parse_normal_button(2, 3), 23);
        assert_eq!(parse_normal_button(12, 0), 120);
    }

    #[test]
    fn parse_multiply_button_values() {
        assert_eq!(parse_multiply_button(0, 0), 0);
        assert_eq!(parse_multiply_button(0, 1), 0);
        assert_eq!(parse_multiply_button(12, 3), 36);
        assert_eq!(parse_multiply_button(2, 3), 6);
        assert_eq!(parse_multiply_button(12, 0), 0);
    }

    #[test]
    fn parse_divide_button_values() {
        assert_eq!(parse_divide_button(0, 1), 0);
        assert_eq!(parse_divide_button(12, 3), 4);
        assert_eq!(parse_divide_button(13, 3), 4);
        assert_eq!(parse_divide_button(9, 1), 9);
    }

    #[test]
    fn parse_backspace_button_values() {
        assert_eq!(parse_backspace_button(123), 12);
        assert_eq!(parse_backspace_button(100), 10);
        assert_eq!(parse_backspace_button(2), 0);
        assert_eq!(parse_backspace_button(0), 0);
    }

    #[test]
    fn pars_oct_button_single_digits() {
        assert_eq!(pars_oct_button(0), 0);
        assert_eq!(pars_oct_button(7), 7);
    }

    #[test]
    fn pars_oct_button_octal_boundaries() {
        assert_eq!(pars_oct_button(8), 10);
        assert_eq!(pars_oct_button(64), 100);
    }

    #[test]
    fn pars_oct_button_repeated_press() {
        let once = pars_oct_button(123);
        assert_eq!(once, 173);
        assert_eq!(pars_oct_button(once), 255);
    }

    #[test]
    fn i64_to_vec_values() {
        assert_eq!(i64to_vec(0), vec![0]);
        assert_eq!(i64to_vec(7), vec![7]);
        assert_eq!(i64to_vec(123), vec![1, 2, 3]);
        assert_eq!(i64to_vec(1005), vec![1, 0, 0, 5]);
    }

     #[test]
    fn parse_replacement_button_values() {
        assert_eq!(parse_replacement_button(123, 2, 3), 133);
        assert_eq!(parse_replacement_button(123, 4, 3), 123);
        assert_eq!(parse_replacement_button(0, 2, 0), 0);
        assert_eq!(parse_replacement_button(0, 0, 1), 1);
        assert_eq!(parse_replacement_button(222, 2, 3), 333);
    }
}
