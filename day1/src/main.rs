use std::{cmp::Reverse, collections::HashMap};

fn main() {
    let input = read_input();
    let ids = parse_ids(&input);
    let votes = count_votes(&ids);
    let sorted = sort_votes_by_score(votes);

    print_top_three(&sorted);
    print_bottom_three(sorted);
}

fn read_input() -> String {
    std::fs::read_to_string("src/input.txt").expect("could not read input.txt")
}

fn parse_ids(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| line.parse().expect("expected an integer"))
        .collect()
}

fn count_votes(ids: &[i32]) -> HashMap<i32, usize> {
    let mut votes = HashMap::new();
    for &id in ids {
        *votes.entry(id).or_default() += 1;
    }
    votes
}

fn sort_votes_by_score(votes: HashMap<i32, usize>) -> Vec<(i32, usize)> {
    let mut sorted: Vec<(i32, usize)> = votes.into_iter().collect();
    sorted.sort_by_key(|(_, score)| Reverse(*score));
    sorted
}

fn print_top_three(sorted: &[(i32, usize)]) {
    let top_three: Vec<_> = sorted.iter().take(3).copied().collect();

    for top3 in &top_three {
        println!("{:?}", top3);
    }

    let result: i64 = top_three.iter().map(|(id, _)| i64::from(*id)).product();

    println!("Result top 3 multiplied: {}", result);
}

fn print_bottom_three(mut sorted: Vec<(i32, usize)>) {
    sorted.sort_by_key(|(_, score)| *score);
    let bottom_three: Vec<_> = sorted.into_iter().take(3).collect();
    for bottom3 in &bottom_three {
        println!("{:?}", bottom3);
    }
    let result_bottom: i64 = bottom_three.iter().map(|(id, _)| i64::from(*id)).product();
    println!("Result bottom 3 multiplied: {}", result_bottom);
}
