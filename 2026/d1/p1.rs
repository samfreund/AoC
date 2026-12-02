use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut ids = HashMap::new();

    for line in reader.lines() {
        let count = ids.entry(line?.trim().parse::<i32>().unwrap()).or_insert(0);
        *count += 1;
    }

    // Convert to Vec of (&K, &V) tuples
    let mut vec: Vec<(&i32, &i32)> = ids.iter().collect();

    // Sort by value (ascending)
    vec.sort_by_key(|&(_, v)| *v);

    for (name, score) in vec {
        println!("{}: {}", name, score);
    }

    Ok(())
}   
