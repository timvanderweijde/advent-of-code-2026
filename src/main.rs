mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

use std::{env, fs, io, path::Path};

fn read_input(day: &str) -> io::Result<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(day)
        .join("input.txt");

    fs::read_to_string(path)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        None | Some("1") => day1::run(&read_input("day1")?),
        Some("2") => day2::run(&read_input("day2")?),
        Some("3") => day3::run(&read_input("day3")?),
        Some("4") => day4::run(&read_input("day4")?),
        Some("5") => day5::run(&read_input("day5")?),
        Some("6") => day6::run(&read_input("day6")?),
        Some("7") => day7::run(&read_input("day7")?),
        _ => return Err("Usage: cargo run -- <1|2|3|4|5|6|7>".into()),
    }

    Ok(())
}