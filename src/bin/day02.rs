use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    use std::collections::HashMap;
    let mut color_values: HashMap<char, i32> = HashMap::new();
    color_values.insert('r', 1);
    color_values.insert('o', 2);
    color_values.insert('y', 3);
    color_values.insert('g', 4);
    color_values.insert('b', 5);
    color_values.insert('v', 6);

    let contents = fs::read_to_string("inputs/day02.txt")?;
    let instructions: Vec<char> = contents.trim().chars().collect();

    let mut pointer: char = 'r';
    let mut travelled_distance: i32 = 0;

    for &instruction in &instructions {
        if pointer == instruction {
            travelled_distance += 6;
            continue;
        }

        let current_value: i32 = color_values.get(&pointer).copied().unwrap_or(0);
        let goal_value: i32 = color_values.get(&instruction).copied().unwrap_or(0);

        if current_value == 0 || goal_value == 0 {
            println!("Something went horribly wrong idk");
            continue;
        }

        if current_value < goal_value {
            travelled_distance += goal_value - current_value;
        } else if current_value > goal_value {
            travelled_distance += 6 - (current_value - goal_value)
        }

        pointer = instruction;
    }

    let last_offset = instructions
        .iter()
        .map(|color| ((7 - color_values[color]) % 6) as usize)
        .max()
        .unwrap_or(0);

    let rearranged_distance = 6 * instructions.len() - last_offset;


    println!("Travelled distance: {}", travelled_distance);
    println!("Rearranged distance: {}", rearranged_distance);

    Ok(())
}