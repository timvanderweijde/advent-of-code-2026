use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i64,
    y: i64,
}

enum ClueKind {
    At(Point),
    From(Point, String),
    Between(String, String),
}

pub fn run(input: &str) {
    let mut points: HashMap<&str, Point> = HashMap::new();

    let result = parse_input(input);

    let mut new_point_found = true;

    while new_point_found {
        new_point_found = false;
        for (name, clue) in &result {
            if points.contains_key(name) {
                continue;
            }

            match clue {
                ClueKind::At(point) => {
                    points.insert(name, *point);
                    new_point_found = true;
                }
                ClueKind::From(offset, from) => {
                    if let Some(from_point) = points.get(from.as_str()) {
                        let new_point = Point {
                            x: from_point.x + offset.x,
                            y: from_point.y + offset.y,
                        };
                        points.insert(name, new_point);
                        new_point_found = true;
                    }
                }
                ClueKind::Between(first, second) => {
                    if let (Some(first_point), Some(second_point)) =
                        (points.get(first.as_str()), points.get(second.as_str()))
                    {
                        let new_point = Point {
                            x: (first_point.x + second_point.x) / 2,
                            y: (first_point.y + second_point.y) / 2,
                        };
                        points.insert(name, new_point);
                        new_point_found = true;
                    }
                }
            }
        }
    }

    println!("Parsed input: {:?}", points.len());
    println!("Shovel at: {:?}", points.get("SHOVEL"));
    println!("X: {:?}", points.get("X"));

    // let csv: String = points
    //     .values()
    //     .map(|point| format!("{},{}\n", point.x, point.y))
    //     .collect();

    // std::fs::write("points.csv", format!("x,y\n{csv}")).expect("Kon points.csv niet schrijven");
}

fn parse_input(input: &str) -> Vec<(&str, ClueKind)> {
    let lines2 = input.trim_end_matches(['\r', '\n']).lines();
    let mut instructions: Vec<(&str, ClueKind)> = Vec::new();

    for l in lines2 {
        if let Some((name, coordinates)) = l.split_once(" is at ") {
            let (x, y) = coordinates.split_once(',').expect("komma ontbreekt");

            let point = Point {
                x: x.parse::<i64>().expect("ongeldige x-coördinaat"),
                y: y.parse::<i64>().expect("ongeldige y-coördinaat"),
            };

            instructions.push((name, ClueKind::At(point)));
        } else if let Some((first, second)) = l.split_once(" is between ") {
            let second_splitted = second
                .split_once(" and ")
                .expect("ongeldige 'from'-instructie");
            instructions.push((
                first,
                ClueKind::Between(second_splitted.0.to_string(), second_splitted.1.to_string()),
            ));
        } else if let Some((first, second)) = l.split_once(" is ") {
            let second_splitted = second
                .split_once(" from ")
                .expect("ongeldige 'from'-instructie");
            let (x, y) = second_splitted.0.split_once(',').expect("komma ontbreekt");

            let point = Point {
                x: x.parse::<i64>().expect("ongeldige x-coördinaat"),
                y: y.parse::<i64>().expect("ongeldige y-coördinaat"),
            };

            instructions.push((first, ClueKind::From(point, second_splitted.1.to_string())));

            let reverse = Point {
                x: -point.x,
                y: -point.y,
            };
            instructions.push((
                second_splitted.1,
                ClueKind::From(reverse, first.to_string()),
            ));
        } else {
            panic!("Ongeldige instructie: {}", l);
        }
    }
    instructions
}
