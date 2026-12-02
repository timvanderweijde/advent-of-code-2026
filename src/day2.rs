
pub fn run(input: &str) {
    let route: String = input.trim_end_matches(['\r', '\n']).to_string();

    println!("{:?}", route.len());

    let result = travel(&route, "roygbv");
    println!("{:?}", result);

    let result = travel_part2(&route, "roygbv");
    println!("{:?}", result);

}

fn travel(route: &str, waypoints: &str) -> Option<usize> {

    if route.is_empty() {
        return Some(0);
    }
    if waypoints.is_empty() {
        return None;
    }

    let mut total = 0;
    let mut index = 0;

    for target in route.chars() {
        let start = (index + 1) % waypoints.len();

        let pos = if let Some(pos) = waypoints[start..].find(target) {
            pos
        } else {
            // Search from the beginning after reaching the end.
            waypoints[..start].find(target)? + (waypoints.len() - start)
        };

        total += pos + 1;
        index = (start + pos) % waypoints.len();
    }
    Some(total)
}
    
fn travel_part2(route: &str, waypoints: &str) -> Option<usize> {
    if route.is_empty() {
        return Some(0);
    }
    let waypoints: Vec<char> = waypoints.chars().collect();
    if waypoints.is_empty() {
        return None;
    }

    let mut remaining: Vec<char> = route.chars().collect();
    let mut total = 0;
    let mut index = 0;

    while !remaining.is_empty() {
        let mut chosen_instruction = None;
        let mut chosen_distance = 0;

        for distance in (1..=waypoints.len()).rev() {
            let target = waypoints[(index + distance) % waypoints.len()];

            let mut passed_target = false;
            for step in 1..distance {
                if waypoints[(index + step) % waypoints.len()] == target {
                    passed_target = true;
                    break;
                }
            }

            if passed_target {
                continue;
            }

            if let Some(instruction) = remaining.iter().position(|&c| c == target) {
                chosen_instruction = Some(instruction);
                chosen_distance = distance;
                break;
            }
        }

        if let Some(instruction) = chosen_instruction {
            remaining.remove(instruction);
            total += chosen_distance;
            index = (index + chosen_distance) % waypoints.len();
        } else {
            return None;
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travels_through_target_characters() {
        let waypoints = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
        let route = "obbvb";

        assert_eq!(travel(route, waypoints), Some(16));
    }

    #[test]
    fn travels_through_target_characters_base() {
        let waypoints = "roygbv";
        let route = "obbvb";

        assert_eq!(travel(route, waypoints), Some(16));
    }

    #[test]
    fn travels_through_target_characters_2() {
        let waypoints = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
        let route = "roygbv";

        assert_eq!(travel(route, waypoints), Some(11));
    }

    #[test]
    fn travels_through_target_characters_3() {
        let waypoints = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
        let route = "vbgyor";

        assert_eq!(travel(route, waypoints), Some(30));
    }

    #[test]
    fn travels_through_target_characters_4() {
        let waypoints = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
        let route = "vvvvvv";

        assert_eq!(travel(route, waypoints), Some(35));
    }

    #[test]
    fn travels_through_target_characters_for_empty_route() {
        let waypoints = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
        let route = "";

        assert_eq!(travel(route, waypoints), Some(0));
    }

    #[test]
    fn travels_through_target_characters_part_2_1() {
        let waypoints = "roygbv";
        let route = "or";

        assert_eq!(travel_part2(route, waypoints), Some(7));
    }

    #[test]
    fn travels_through_target_characters_part_2_2() {
        let waypoints = "roygbv";
        let route = "vrvbvg";

        assert_eq!(travel_part2(route, waypoints), Some(33));
    }

     #[test]
    fn travels_through_target_characters_part_2_3() {
        let waypoints = "roygbv";
        let route = "groovyyoyo";

        assert_eq!(travel_part2(route, waypoints), Some(55));
    }

     #[test]
    fn travels_through_target_characters_part_2_4() {
        let waypoints = "roygbv";
        let route = "roygbvroygbvroygbv";

        assert_eq!(travel_part2(route, waypoints), Some(103));
    }

    #[test]
    fn part2_uses_all_repeated_instructions() {
        assert_eq!(travel_part2("ooo", "roygbv"), Some(13));
    }

    #[test]
    fn part2_stops_at_first_matching_waypoint() {
        assert_eq!(travel_part2("a", "aba"), Some(2));
    }

    #[test]
    fn part2_handles_missing_targets_and_empty_inputs() {
        assert_eq!(travel_part2("ox", "roygbv"), None);
        assert_eq!(travel_part2("o", ""), None);
        assert_eq!(travel_part2("", ""), Some(0));
    }
}