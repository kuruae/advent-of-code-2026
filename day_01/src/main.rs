use std::collections::HashMap;
use std::error::Error;
use std::fs;

const INPUT: &str = "src/input.txt";

fn get_top_three(map: &HashMap<u32, u32>) -> [u32; 3] {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| Reverse(count));

    let mut top = [0; 3];
    for (slot, &(&key, _)) in top.iter_mut().zip(&entries) {
        *slot = key;
    }
    top
}

fn get_bottom_three(map: &HashMap<u32, u32>) -> (u32, u32, u32) {
    let mut entries: Vec<(&u32, &u32)> = map.iter().collect();

    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let first = entries.first().map_or(0, |&(key, _)| *key);
    let second = entries.get(1).map_or(0, |&(key, _)| *key);
    let third = entries.get(2).map_or(0, |&(key, _)| *key);

    (first, second, third)
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = fs::read_to_string(INPUT).expect("Unable to read file");
    let values: Vec<u32> = file
        .split_whitespace()
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();

    if values.is_empty() {
        return Err("Vector is empty".into());
    }

    let mut map: HashMap<u32, u32> = HashMap::new();
    for v in values {
        *map.entry(v).or_default() += 1;
    }

    let (first, second, third) = get_bottom_three(&map);

    println!("{}", first * second * third);
    Ok(())
}
