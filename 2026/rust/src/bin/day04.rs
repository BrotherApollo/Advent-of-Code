use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>>  {
    let input = fs::read_to_string("inputs/day04.txt")?;
    println!("Loaded {} lines for Day 4", input.lines().count());

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));

    Ok(())
}

fn min_instructions(barcode: &str) -> usize {
    for instr_count in 1..=barcode.len() {
        let mut pat: Vec<Option<char>> = vec![None; instr_count];
        let mut fits: bool = true;
        for (index, char) in barcode.chars().enumerate() {
            if char == '?' {continue};
            let slot = index % instr_count;
            if pat[slot] == None {
                pat[slot] = Some(char);
            } else if pat[slot] != Some(char) {
                fits = false;
                break;
            }
        }
        if fits {
            return instr_count;
        };
    }
    0
}

fn part1(input: &str) -> usize {
    let mut total = 0;
    for barcode in input.lines() {
        total += min_instructions(&barcode);
    }
    total
}

fn part2(input: &str) -> usize {
    let big_barcode = input.lines().collect::<String>();
    min_instructions(&big_barcode)
}

#[test]
fn sample_barcodes() {
    let cases = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    for (barcode, expected) in cases {
        assert_eq!(min_instructions(barcode), expected, "barcode {barcode}");
    }
}

#[test]
fn sample_total() {
    let sample = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
    assert_eq!(part1(sample), 16);
}

#[test]
fn wildcard_does_not_erase_a_color_conflict() {
    assert_eq!(min_instructions("r?g"), 3);
}

#[test]
fn part2_sample() {
    let sample = "\
    rro??\n\
    ?g\n\
    ?g???\n\
    ??r?????\n\
    ??g?\n\
    ??\n\
    yy?v?o\n\
    ???v\n\
    b?g??\n\
    ?y??v?or\n\
    ????r?o\n\
    ??\n\
    ?????\n\
    ?r??v?r\n\
    ";
    assert_eq!(part2(sample), 16);
}
