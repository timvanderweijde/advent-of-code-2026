use std::{cmp::Reverse, collections::HashMap};

fn main() {
    let input = std::fs::read_to_string("src/input.txt").expect("could not read input.txt");

    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.parse().expect("expected an integer"))
        .collect();

    let mut votes: HashMap<i32, usize> = HashMap::new();

    for &id in &ids {
        *votes.entry(id).or_default() += 1;
    }

    let mut sorted: Vec<(i32, usize)> = votes.into_iter().collect();
    sorted.sort_by_key(|(_, score)| Reverse(*score));

    let top_three: Vec<_> = sorted.iter().take(3).copied().collect();

    for top3 in &top_three {
        println!("{:?}", top3);
    }

    let result: i32 = top_three.iter().map(|(id, _)| *id).product();

    println!("Result top 3 multiplied: {}", result);

    sorted.sort_by_key(|(_, score)| *score);
    let bottom_three: Vec<_> = sorted.into_iter().take(3).collect();
    for bottom3 in &bottom_three {
        println!("{:?}", bottom3);
    }
    let result_bottom: i32 = bottom_three.iter().map(|(id, _)| *id).product();
    println!("Result bottom 3 multiplied: {}", result_bottom);
}
