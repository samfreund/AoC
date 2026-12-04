use itertools::Itertools;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("input1.txt")?;
    let reader = BufReader::new(file);
    let mut count = 0;
    let chars = ['r', 'o', 'y', 'g', 'b', 'v'];

    for line in reader.lines() {
        let line = line?;

        'outer: for length in 1..=10 {
            for combo in std::iter::repeat(chars.iter())
                .take(length)
                .multi_cartesian_product()
            {
                let guess: String = combo.into_iter().collect();
                if val(&line, &guess) {
                    count += length;
                    break 'outer;
                }
            }
        }
    }

    println!("{}", count);

    Ok(())
}

fn val(actual: &str, guess: &str) -> bool {
    for (i, c) in actual.chars().enumerate() {
        if c == '?' {
            continue;
        }

        if c != guess.as_bytes()[i % guess.len()] as char {
            return false;
        }
    }

    return true;
}
