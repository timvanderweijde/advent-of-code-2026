pub fn run(input: &str) {
    let forest = parse_forest(input);

    let p: i64 = count_perfect_squares(forest);

    println!("{:?}", p);

    let forest2 = parse_forest(input);
    let pday2: i64 = count_perfect_squares_day2(forest2);
    println!("{:?}", pday2);
}

fn parse_forest(input: &str) -> Vec<Vec<char>> {
    input
        .trim_end_matches(['\r', '\n'])
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn count_perfect_squares(forest: Vec<Vec<char>>) -> i64 {
    let mut counter: i64 = 0;

    for rij in 0..forest.len() {
        for kolom in 0..forest[rij].len() {
            if forest[rij][kolom] == '#' {
                // Dit is een mogelijke linkerbovenhoek.

                for rechts in kolom + 1..forest[rij].len() {
                    if forest[rij][rechts] == '#' {
                        let breedte = rechts - kolom;
                        if rij + breedte < forest.len()
                            && forest[rij + breedte][kolom] == '#'
                            && forest[rij + breedte][rechts] == '#'
                        {
                            counter += 1;
                        }
                    }
                }
            }
        }
    }
    return counter;
}

fn count_perfect_squares_day2(forest: Vec<Vec<char>>) -> i64 {
    use std::collections::HashSet;

    let mut trees = Vec::new();
    for (row, line) in forest.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == '#' {
                trees.push((row as isize, col as isize));
            }
        }
    }

    let positions: HashSet<_> = trees.iter().copied().collect();
    let mut counter = 0;
    for &(row1, col1) in &trees {
        for &(row2, col2) in &trees {
            if (row1, col1) == (row2, col2) {
                continue;
            }

            let row_difference = row2 - row1;
            let column_difference = col2 - col1;
            if positions.contains(&(row1 + column_difference, col1 - row_difference))
                && positions.contains(&(row2 + column_difference, col2 - row_difference))
            {
                counter += 1;
            }
        }
    }

    counter / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_perfect_square_1() {
        let forest: Vec<Vec<char>> = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ];

        let result = count_perfect_squares(forest);
        assert_eq!(result, 1);
    }

    #[test]
    fn find_perfect_square_2() {
        let forest: Vec<Vec<char>> = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '#', '.', '.', '.'],
            vec!['.', '.', '#', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '#', '.', '#'],
        ];

        let result = count_perfect_squares(forest);
        assert_eq!(result, 2);
    }

     #[test]
    fn find_perfect_square_day2() {
        let forest: Vec<Vec<char>> = vec![
            vec!['.', '#', '.', '.', '.'],
            vec!['.', '#', '.', '.', '#'],
            vec!['.', '.', '#', '.', '#'],
            vec!['#', '.', '.', '.', '.'],
            vec!['.', '.', '#', '#', '.'],
        ];

        let result = count_perfect_squares_day2(forest);
        assert_eq!(result, 1);
    }

    #[test]
    fn counts_rotated_and_overlapping_squares() {
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
            ("#.\n.#", 0),
        ];

        for (input, expected) in cases {
            assert_eq!(count_perfect_squares_day2(parse_forest(input)), expected, "{input}");
        }
    }

    #[test]
    fn parse_forest_input() {
        let forest_input = "#...#\n.....\n.....\n.....\n#...#";

        assert_eq!(
            parse_forest(forest_input),
            vec![
                vec!['#', '.', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '.', '.', '#'],
            ]
        );
    }

    #[test]
    fn parse_forest_input_2() {
        let forest_input = "#...#\n.....\n..#.#\n.....\n#.#.#";

        assert_eq!(
            parse_forest(forest_input),
            vec![
                vec!['#', '.', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['.', '.', '#', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '#', '.', '#'],
            ]
        );
    }
}
