use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut vec = Vec::<(usize, usize)>::new();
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

    for (x, y) in vec.iter() {
        let below: Vec<&(usize, usize)> = vec.iter().filter(|n| n.0 == *x && n.1 > *y).collect();

        for (_, y_b) in below.iter() {
            let length = *y_b - *y;

            if vec.contains(&(*x + length, *y)) && vec.contains(&(*x + length, *y_b)) {
                count += 1;
            }
        }
    }

    println!("{}", count);

    Ok(())
}
