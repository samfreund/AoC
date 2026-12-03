use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashSet;

fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut vec = Vec::<(isize, isize)>::new();
    let mut y_init = 0;
    let mut count = 0;

    for line in reader.lines() {
        let mut x_init = 0;
        for c in line?.chars() {
            if c == '#' {
                vec.push((x_init, y_init));
            }
            x_init += 1;
        }
        y_init += 1;
    }

    let set: HashSet<(isize, isize)> = vec.iter().cloned().collect();

    for (x, y) in vec.iter() {
        for (x_2, y_2) in vec.iter().filter(|n| n.0 >= *x && n.1 > *y) {
            if x == x_2 && y == y_2 {
                continue;
            }

            let x_diff = (*x - *x_2).abs();
            let y_diff = (*y - *y_2).abs();

            if set.contains(&(x + y_diff, y - x_diff)) && set.contains(&(x + x_diff + y_diff, y - x_diff + y_diff)) {
                count += 1;
            }

        }
    }

    println!("{}", count);

    Ok(())
}
