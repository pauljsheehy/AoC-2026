use std::fs;

const DISTANCES: [[u8; 6]; 6] = [
    // r  o  y  g  b  v
    [  6, 1, 2, 3, 4, 5 ], // r
    [  5, 6, 1, 2, 3, 4 ], // o
    [  4, 5, 6, 1, 2, 3 ], // y
    [  3, 4, 5, 6, 1, 2 ], // g
    [  2, 3, 4, 5, 6, 1 ], // b
    [  1, 2, 3, 4, 5, 6 ], // v
];


fn color_index(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color: {}", color),
    }
}

fn calculate_distance(input: &str) -> u64 {
    let mut current: usize = 0;
    let mut total: u64 = 0;

    for color in input.trim().chars() {
        let destination = color_index(color);

        total += DISTANCES[current][destination] as u64;

        current = destination;
    }

    total
}


fn calculate_max_distance(input: &str) -> u64 {
    // Count the available instructions for each color.
    let mut counts: [u64; 6] = [0; 6];

    for color in input.trim().chars() {
        counts[color_index(color)] += 1;
    }

    // Optimal order: r, v, b, g, y, o.
    const ORDER: [usize; 6] = [0, 5, 4, 3, 2, 1];

    let mut current: usize = 0;
    let mut total: u64 = 0;

    for destination in ORDER {
        let count = counts[destination];

        // Skip colors with no available instructions.
        if count == 0 {
            continue;
        }

        // Distance to the first waypoint of this color.
        total += DISTANCES[current][destination] as u64;

        // Each remaining instruction moves six spaces.
        total += (count - 1) * 6;

        current = destination;
    }

    total
}


fn main() {
    let input = fs::read_to_string("inputs/day02.txt")
        .expect("Could not read input file");

    let part1 = calculate_distance(&input);
    let part2 = calculate_max_distance(&input);

    println!("Part 1 answer: {}", part1);
    println!("Part 2 answer: {}", part2);
}


