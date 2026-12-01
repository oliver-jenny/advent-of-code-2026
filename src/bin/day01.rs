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

    let mut ranked: Vec<(i32, usize)> = counts.into_iter().collect();

    ranked.sort_by_key(|&(number, count)| (Reverse(count), number));

    let top_product: i32 = ranked
        .iter()
        .take(3)
        .map(|&(number, _)| number)
        .product();

    let bottom_product: i32 = ranked
        .iter()
        .rev()
        .take(3)
        .map(|&(number, _)| number)
        .product();

    println!("Top three product = {top_product}");
    println!("Bottom three product = {bottom_product}");

    Ok(())
}