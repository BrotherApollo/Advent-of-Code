use std::collections::HashMap;
use std::collections::VecDeque;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/day06.txt")?;
    println!("Loaded {} lines for Day 6.", input.lines().count());

    println!("Part 1: {}", part1(&input));
    let anchors = [(47, 30), (29, 59), (56, 35)];
    let (x, y) = part2(&input, anchors, 2026);
    println!("Part 2: {x},{y}");

    Ok(())
}

fn parse_neighbors(nodes: &str) -> Vec<usize> {
    nodes
        .split(',')
        .map(|id| id.parse::<usize>().expect("invalid neighbor ID"))
        .collect()
}

fn distance_from(id: usize, map: &HashMap<usize, Vec<usize>>) -> HashMap<usize, usize> {
    let mut distance: HashMap<usize, usize> = HashMap::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    queue.push_back(id);
    distance.insert(id, 0);
    while let Some(current) = queue.pop_front() {
        let neighbors = map.get(&current).expect("queued light missing from map");
        let curr_distance = distance[&current];

        for &neighbor in neighbors {
            if distance.contains_key(&neighbor) {
                continue;
            };
            distance.insert(neighbor, curr_distance + 1);
            queue.push_back(neighbor);
        }
    }

    distance
}

fn map_builder(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut map: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in input.lines() {
        if let Some((key, nodes)) = line.split_once("-") {
            let key = key.parse::<usize>().expect("invalid light ID");
            let nodes = parse_neighbors(nodes);
            // dbg!(key, &nodes);

            for neighbor in nodes {
                map.entry(key).or_default().push(neighbor);
                map.entry(neighbor).or_default().push(key);
            }
        };
    }

    map
}

fn part1(input: &str) -> usize {
    let map = map_builder(input);
    let mut distance: HashMap<usize, usize> = HashMap::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    for (&id, neighbors) in &map {
        if neighbors.len() < 4 {
            queue.push_back(id);
            distance.insert(id, 0);
        };
    }

    while let Some(current) = queue.pop_front() {
        let neighbors = map.get(&current).expect("queued light missing from map");
        let curr_distance = distance[&current];

        for &neighbor in neighbors {
            if distance.contains_key(&neighbor) {
                continue;
            };
            distance.insert(neighbor, curr_distance + 1);
            queue.push_back(neighbor);
        }
    }
    // dbg!(&distance);
    let (&id, _) = distance
        .iter()
        .max_by_key(|(_, hops)| **hops)
        .expect("no lights reached");

    id
}

fn man_dist_to_coord(
    id: usize,
    a_distance: &HashMap<usize, usize>,
    b_distance: &HashMap<usize, usize>,
    width: usize,
) -> (i32, i32) {
    let a = a_distance[&id] as i32;
    let b = b_distance[&id] as i32;
    let width = width as i32;

    let x = (width + a - b) / 2;
    let y = a - x;
    (x, y)
}

fn transformations((x, y): (i32, i32)) -> [(i32, i32); 8] {
    [
        (x, y),
        (-x, y),
        (x, -y),
        (-x, -y),
        (y, x),
        (-y, x),
        (y, -x),
        (-y, -x),
    ]
}

fn fix_orientation(local: [(i32, i32); 3], anchors: [(i32, i32); 3]) -> usize {
    let offset = |point: (i32, i32), origin: (i32, i32)| {
        (point.0 - origin.0, point.1 - origin.1)
    };

    let local_two = transformations(offset(local[1], local[0]));
    let local_three = transformations(offset(local[2], local[0]));
    let expected_two = offset(anchors[1], anchors[0]);
    let expected_three = offset(anchors[2], anchors[0]);

    for index in 0..8 {
        if local_two[index] == expected_two && local_three[index] == expected_three {
            return index;
        }
    }

    panic!("no orientation matches the anchors");
}

fn part2(input: &str, anchors: [(i32, i32); 3], target: usize) -> (i32, i32) {
    let map = map_builder(input);
    let mut corners: Vec<usize> = Vec::new();

    for (&id, neighbors) in &map {
        if neighbors.len() == 2 {
            corners.push(id);
        };
    }

    let corner_a: usize = corners.pop().expect("no corners found");
    let a_distance = distance_from(corner_a, &map);

    let corner_b: usize = corners
        .into_iter()
        .min_by_key(|id| a_distance[id])
        .expect("no second corner found");
    // dbg!(corner_a, corner_b);

    let b_distance = distance_from(corner_b, &map);

    let width = a_distance[&corner_b];

    // Local coordinates for the anchor lights.
    let one = man_dist_to_coord(1, &a_distance, &b_distance, width);
    let two = man_dist_to_coord(2, &a_distance, &b_distance, width);
    let three = man_dist_to_coord(3, &a_distance, &b_distance, width);

    let orientation = fix_orientation([one, two, three], anchors);

    // Alright we have the transformation, now time to find the target
    let target_coords = man_dist_to_coord(target, &a_distance, &b_distance, width);
    let reduced_target = (target_coords.0 - one.0, target_coords.1 - one.1);
    let transformed_target = transformations(reduced_target)[orientation];
    let final_target = (transformed_target.0 + anchors[0].0, transformed_target.1 + anchors[0].1);

    final_target
}

#[cfg(test)]
const SAMPLE_MANUAL: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

#[test]
fn sample_center_light() {
    assert_eq!(part1(SAMPLE_MANUAL), 6);
}

#[test]
fn sample_distances_from_light_four() {
    let map = map_builder(SAMPLE_MANUAL);
    let distances = distance_from(4, &map);

    assert_eq!(distances.get(&6), Some(&2));
    assert_eq!(distances.get(&7), Some(&4));
}

#[test]
fn sample_local_coordinates() {
    let map = map_builder(SAMPLE_MANUAL);
    let a_distance = distance_from(7, &map);
    let b_distance = distance_from(3, &map);
    let width = a_distance[&3];

    assert_eq!(
        man_dist_to_coord(1, &a_distance, &b_distance, width),
        (2, 1)
    );
    assert_eq!(
        man_dist_to_coord(6, &a_distance, &b_distance, width),
        (1, 1)
    );
    assert_eq!(
        man_dist_to_coord(7, &a_distance, &b_distance, width),
        (0, 0)
    );
}

#[test]
fn reversed_connections_have_the_same_center() {
    let manual = "8-7,6\n9-6\n4-1,9\n6-1,5\n7-5\n2-5,9\n1-3\n3-8\n";
    assert_eq!(part1(manual), 6);
}

#[test]
fn blank_lines_are_ignored() {
    let manual = "\n7-8\n6-9,8\n\n1-4,6\n5-7,6,2\n   \n9-2,4\n3-1\n8-3\n\n";
    assert_eq!(part1(manual), 6);
}

#[test]
fn orientation_matches_both_anchor_offsets() {
    let local = [(2, 3), (3, 4), (3, 3)];
    let anchors = [(10, 20), (11, 21), (10, 21)];

    assert_eq!(fix_orientation(local, anchors), 4);
}

#[test]
fn part2_sample() {
    // Anchor coordinates are listed in light ID order: 1, 2, 3.
    let anchors = [(11, 20), (10, 22), (12, 20)];
    assert_eq!(part2(SAMPLE_MANUAL, anchors, 7), (12, 22));
}

#[test]
#[ignore = "requires local inputs/day06.txt"]
fn part2_real_input() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day06.txt");
    let manual = fs::read_to_string(path).expect("missing local Day 6 input");
    let anchors = [(47, 30), (29, 59), (56, 35)];
    let (x, y) = part2(&manual, anchors, 2026);

    // Shortest wire paths from light 2026 to lights 1, 2, and 3.
    let anchor_hops = [29, 18, 33];
    for (index, ((anchor_x, anchor_y), hops)) in anchors.into_iter().zip(anchor_hops).enumerate() {
        let distance = x.abs_diff(anchor_x) + y.abs_diff(anchor_y);
        assert_eq!(distance, hops, "distance to light {}", index + 1);
    }
}
