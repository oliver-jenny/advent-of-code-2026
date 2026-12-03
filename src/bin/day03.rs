use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("inputs/day03.txt")?;

    let mut trees = Vec::new();

    for (y, line) in contents.lines().enumerate() {
        for (x, cell) in line.chars().enumerate() {
            if cell == '#' {
                trees.push((x as i64, y as i64));
            }
        }
    }

    use std::collections::HashSet;

    let tree_set: HashSet<_> = trees.iter().copied().collect();
    let mut side_matches = 0;

    for (i, &(ax, ay)) in trees.iter().enumerate() {
        for &(bx, by) in &trees[i + 1..] {
            let dx = bx - ax;
            let dy = by - ay;

            for (rx, ry) in [(-dy, dx), (dy, -dx)] {
                if tree_set.contains(&(ax + rx, ay + ry))
                    && tree_set.contains(&(bx + rx, by + ry))
                {
                    side_matches += 1;
                }
            }
        }
    }

    let squares = side_matches / 4;

    println!("squares: {}", squares);

    Ok(())
}
