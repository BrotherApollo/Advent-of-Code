use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/day03.txt")?;
    println!("Loaded {} lines for Day 3", input.lines().count());

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn string_to_bool_bag(input_string: &str)-> Vec<Vec<bool>> {
    //Is my python dev showing? I need to do somemore reading on .map()
    let mut grid: Vec<Vec<bool>> = Vec::new();
    for row in input_string.lines() {
        let mut bool_row = Vec::new();
        for char in row.chars() {
            bool_row.push(char=='#');
        }
        grid.push(bool_row);
    };
    grid
}

fn part1(input: &str) -> usize {
    let mut count = 0;
    let grid = string_to_bool_bag(input);
    let rows = grid.len();
    let cols = grid[0].len();
    // dbg!(grid);

    for row in 0..rows {
        for col in 0..cols {
            let limit = std::cmp::min(rows-row, cols-col);
            // dbg!(row, col, limit);
            for delta in 1..limit {
                let bools = [
                    grid[row][col],
                    grid[row][col+delta],
                    grid[row+delta][col],
                    grid[row+delta][col+delta],
                ];
                if bools.iter().all(|ok| *ok) {
                    count += 1;
                }
            }
        }
    }
    
    count
}

fn is_square(grid:&Vec<Vec<bool>>, row:usize, col:usize, rows:usize, cols:usize)-> usize {
    let mut count = 0;
    for row_delta in 0..(rows-row) {
        for col_delta in 1..(cols-col) {
            if row_delta > col {continue};
            if (row + row_delta + col_delta) >= rows {continue};

            let bools = [
            grid[row+row_delta][col+col_delta],
            grid[row+col_delta][col-row_delta],
            grid[row+row_delta+col_delta][col+col_delta-row_delta],
           ];

           if bools.iter().all(|ok| *ok) {
                    count += 1;
                }
        };
    };
    count
}

fn part2(input: &str) -> usize {
    let mut count = 0;
    let grid = string_to_bool_bag(input);
    let rows = grid.len();
    let cols = grid[0].len();
    // dbg!(grid);

    for row in 0..rows {
        for col in 0..cols {
            if !grid[row][col] {continue};
            count += is_square(&grid, row, col, rows, cols);
        }
    }
    
    count
}

#[test]
fn part1_sample_maps() {
    let cases = [
        (
            "four corners",
            "\
            #...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#",
            1,
        ),
        (
            "offset square",
            "\
            .#..#\n\
            .....\n\
            .....\n\
            .#..#\n\
            .....",
            1,
        ),
        (
            "adjacent corners",
            "\
            .....\n\
            .....\n\
            .##..\n\
            .##..\n\
            .....",
            1,
        ),
        (
            "one square with extra marks",
            "\
            #.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#",
            1,
        ),
        (
            "nested squares",
            "\
            #..#\n\
            .##.\n\
            .##.\n\
            #..#",
            2,
        ),
        (
            "overlapping squares",
            "\
            #...#\n\
            .....\n\
            ..#.#\n\
            .....\n\
            #.#.#",
            2,
        ),
        (
            "two squares on a rectangular map",
            "\
            #...#..\n\
            .......\n\
            ..#...#\n\
            .......\n\
            #...#..\n\
            .......\n\
            ..#...#",
            2,
        ),
        (
            "two squares with extra marks",
            "\
            .##..\n\
            .##.#\n\
            .....\n\
            #.##.\n\
            ..##.",
            2,
        ),
        (
            "four small and one large",
            "\
            #.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#",
            5,
        ),
        (
            "full five by five",
            "\
            #####\n\
            #####\n\
            #####\n\
            #####\n\
            #####",
            30,
        ),
    ];

    for (name, map, expected) in cases {
        assert_eq!(part1(map), expected, "{name}");
    }
}

#[test]
fn part2_sample_maps() {
    let cases = [
        (
            "axis-aligned square",
            "\
            #...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#",
            1,
        ),
        (
            "tilted square",
            "\
            .#...\n\
            ....#\n\
            .....\n\
            #....\n\
            ...#.",
            1,
        ),
        (
            "diamond",
            "\
            ..#..\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..",
            1,
        ),
        (
            "wide tilted square",
            "\
            ....#..\n\
            .......\n\
            #......\n\
            .......\n\
            ......#\n\
            .......\n\
            ..#....",
            1,
        ),
        (
            "evenly spaced marks",
            "\
            #..#..#\n\
            .......\n\
            .......\n\
            #..#..#\n\
            .......\n\
            .......\n\
            #..#..#",
            6,
        ),
        (
            "tilted pattern",
            "\
            ..#....\n\
            ....#..\n\
            .#....#\n\
            ...#...\n\
            #....#.\n\
            ..#....\n\
            ....#..",
            6,
        ),
        (
            "mixed orientations",
            "\
            #.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#",
            5,
        ),
        (
            "full seven by seven",
            "\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######",
            196,
        ),
    ];

    for (name, map, expected) in cases {
        assert_eq!(part2(map), expected, "{name}");
    }
}
