use std::{fs, io};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("inputs/day01.txt")?;
    println!("Loaded {} lines for Day 1.", input.lines().count());
    

    let mut map = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().unwrap();
        *map.entry(num).or_insert(0) += 1;  
    }

    // dbg!(&map);

    let mut vec: Vec<_> = map.iter().collect();
    // vec.sort_by_key(|(_num, count)| std::cmp::Reverse(**count));
    vec.sort_by_key(|(_num, count)| **count);

    let top3: Vec<i32> = vec.iter().take(3).map(|(number, _count)| **number).collect();

    dbg!(&top3);

    let product: i32 = top3.iter().product();

    dbg!(&product);
    Ok(())
}
