use std::{fs, io};

fn main() -> io::Result<()> {
    let mut input = fs::read_to_string("inputs/day02.txt")?;
    println!("Loaded {} chars for Day 2.", input.chars().count());
    let mut input: Vec<char> = input.trim_end().chars().collect();
    
    // part 2 presorting
    let sortorder = ['r' , 'v', 'b', 'g', 'y', 'o'];
    let rank = |ch: &char| sortorder.iter().position(|color| *color == *ch);
    input.sort_by_key(|ch| rank(ch));


    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut waypoints = rainbow.iter().cycle();
    waypoints.next(); //getting it sarted on the right color

    let mut steps = 0;

    for ch in input {
        let mut step = waypoints.next();
        steps += 1;
        // println!("{} {:?}", ch, step);

        while Some(&ch) != step {
            step = waypoints.next();
            steps += 1;
        }

        
    }
    println!("{steps}");
    Ok(())
}