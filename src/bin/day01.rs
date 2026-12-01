use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("inputs/day01.txt")?;
    let numbers: Vec<i32> = contents
        .lines()
        .map(|line| line.trim().parse())
        .collect::<Result<_, _>>()?;

    use std::{cmp::Reverse, collections::HashMap};

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &number in &numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut top_three: Vec<(i32, usize)> = counts.into_iter().collect();
    top_three.sort_by_key(|&(number, count)| (Reverse(count), number));
    top_three.truncate(3);

    let product: i32 = top_three.iter().map(|&(number, _)| number).product();
    println!("{product}");

    Ok(())
}