use std::fs;

fn main() -> std::io::Result<()> {
    let contents = fs::read_to_string("input.txt")?;
    let mut prior : char = 'r';
    let mut distance = 0;
    let waypoints = "roygbvroygbv";

    for c in contents.chars() {
         let index = waypoints.find(prior).unwrap(); 
         let trimmed = &waypoints[(index + 1)..];
         let travel = trimmed.find(c).unwrap() + 1;
         distance += travel;
         println!("{}, {}, {}, {}", c, trimmed, travel, distance);
         prior = c;
    }

    Ok(())
}   
