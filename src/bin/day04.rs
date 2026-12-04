use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("inputs/day04.txt")?;

    let total_instructions: usize = contents.lines().map(min_instructions).sum();

    println!("total instructions: {}", total_instructions);

    let barcode: String = contents.lines().collect();
    println!("Part 2: {}", min_instructions(&barcode));

    Ok(())
}

fn min_instructions(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();

    'lengths: for length in 1..barcode.len() {
        let mut slots = vec![b'?'; length];

        for (index, &color) in barcode.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = index % length;
            if slots[slot] != b'?' && slots[slot] != color {
                continue 'lengths;
            }

            slots[slot] = color;
        }

        return length;
    }

    barcode.len()
}
