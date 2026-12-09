use std::collections::HashMap;

pub fn parse(input: &str) -> Vec<u32> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse::<u32>().ok())
        .collect()
}

fn counts(values: &[u32]) -> HashMap<u32, u32> {
    let mut map: HashMap<u32, u32> = HashMap::new();
    for &v in values {
        *map.entry(v).or_default() += 1;
    }
    map
}

pub fn part1(values: &[u32]) -> Result<u32, &'static str> {
    if values.is_empty() {
        return Err("input is empty");
    }

    let map = counts(values);
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let mut top = [0u32; 3];
    for (slot, &(&key, _)) in top.iter_mut().zip(&entries) {
        *slot = key;
    }

    Ok(top[0] * top[1] * top[2])
}

pub fn part2(values: &[u32]) -> Result<u32, &'static str> {
    if values.is_empty() {
        return Err("input is empty");
    }

    let map = counts(values);
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let first = entries.first().map_or(0, |&(key, _)| *key);
    let second = entries.get(1).map_or(0, |&(key, _)| *key);
    let third = entries.get(2).map_or(0, |&(key, _)| *key);

    Ok(first * second * third)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn sample_part1() {
        let values = parse(SAMPLE);
        assert_eq!(part1(&values).unwrap(), 186_276);
    }

    #[test]
    fn sample_part2() {
        let values = parse(SAMPLE);
        assert_eq!(part2(&values).unwrap(), 193_050);
    }
}
