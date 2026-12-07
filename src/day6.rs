use std::collections::{HashMap, VecDeque};

pub fn run(input: &str) {
    let neighbors = parse_input(input);
    let side_length = (neighbors.len() as f64).sqrt() as usize;
    let positions = grid_positions(&neighbors, side_length);

    let middle = side_length / 2;
    let mut center_id = None;
    for (&node, &(row, column)) in &positions {
        if row == middle && column == middle {
            center_id = Some(node);
        }
    }
    println!("Part 1: {}", center_id.unwrap());

    let light_1 = positions[&1];

    let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for &row_direction in &directions {
        for &column_direction in &directions {
            if row_direction.0 * column_direction.0 + row_direction.1 * column_direction.1 != 0 {
                continue;
            }

            let to_coordinates = |(row, column): (usize, usize)| {
                let row = row as i32 - light_1.0 as i32;
                let column = column as i32 - light_1.1 as i32;
                (
                    47 + row * row_direction.0 + column * column_direction.0,
                    30 + row * row_direction.1 + column * column_direction.1,
                )
            };

            if to_coordinates(positions[&2]) == (29, 59)
                && to_coordinates(positions[&3]) == (56, 35)
            {
                let (x, y) = to_coordinates(positions[&2026]);
                println!("Part 2: {x},{y}");
                return;
            }
        }
    }

    panic!("Could not orient the grid using lights 1, 2, and 3");
}

fn parse_input(input: &str) -> HashMap<i32, Vec<i32>> {
    let mut neighbors: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (node, connected_nodes) = line.split_once('-').unwrap();
        let node = node.trim().parse::<i32>().unwrap();

        for connected_node in connected_nodes.split(',') {
            let connected_node = connected_node.trim().parse::<i32>().unwrap();
            neighbors.entry(node).or_default().push(connected_node);
            neighbors.entry(connected_node).or_default().push(node);
        }
    }

    neighbors
}

fn grid_positions(
    neighbors: &HashMap<i32, Vec<i32>>,
    side_length: usize,
) -> HashMap<i32, (usize, usize)> {
    let corners: Vec<i32> = neighbors
        .iter()
        .filter(|(_, connected_nodes)| connected_nodes.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    let first_corner = corners[0];
    let from_first = distances_from(first_corner, neighbors);
    let second_corner = *corners
        .iter()
        .find(|&&corner| corner != first_corner && from_first[&corner] == side_length - 1)
        .unwrap();
    let from_second = distances_from(second_corner, neighbors);

    neighbors
        .keys()
        .map(|&node| {
            let first = from_first[&node];
            let second = from_second[&node];
            let row = (first + second - (side_length - 1)) / 2;
            let column = (first + side_length - 1 - second) / 2;
            (node, (row, column))
        })
        .collect()
}

fn distances_from(start: i32, neighbors: &HashMap<i32, Vec<i32>>) -> HashMap<i32, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        for &neighbor in &neighbors[&node] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distances[&node] + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}
