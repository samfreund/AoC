use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input2.txt")?;
    let input = input.trim();
    let chars: Vec<char> = input.chars().collect();

    'outer: for i in 1..10000 {
        let mut dupe = chars.clone();
        let mut chunks = dupe.chunks_mut(i);
        let mut base = chunks.next().unwrap();
        for chunk in chunks {
            if !comp(base, chunk) {
                continue 'outer;
            }
        }
        println!("{}", i);
        break;
    }

    Ok(())
}

fn comp(base: &mut [char], chunk: &[char]) -> bool {
    for i in 0..chunk.len() {
        if chunk[i] == '?' {
            continue;
        }

        if base[i] == '?' {
            base[i] = chunk[i];
        }

        if base[i] != chunk[i] {
            return false;
        }
    }

    return true;
}
