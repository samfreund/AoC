use std::fs;
use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let contents = fs::read_to_string("input.txt")?;
    let mut prior : char = 'r';
    let mut distance = 0;
    let mut opts = HashMap::new();

    for c in contents.chars() {
        if c == '\n' {continue};
        let count = opts.entry(c).or_insert(0);
        *count += 1;
    }

    while !opts.is_empty() {
        let mut greatest_dist : (char, usize) = ('x', 0);
        for k in opts.keys() {
            let k_dist = calc_travel(prior, *k);
            if k_dist > greatest_dist.1 {
                greatest_dist = (*k, k_dist);
            }
        }

        let count = opts.get_mut(&greatest_dist.0).unwrap();
        if *count == 1 {
            opts.remove(&greatest_dist.0);
        } else {
            *count -= 1;
        }

        prior = greatest_dist.0;
        distance += greatest_dist.1;
    }

    println!("{}", distance);

    Ok(())
}   

fn calc_travel(prior: char, c: char) -> usize {
    let waypoints = "roygbvroygbv";

    let index = waypoints.find(prior).unwrap(); 
    let trimmed = &waypoints[(index + 1)..];
    trimmed.find(c).unwrap() + 1
}
